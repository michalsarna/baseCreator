//! The four programs that share the project file (`.cre`): which one created a project, whether another one is installed on this
//! computer, how to start it with a file and where it can be downloaded.
//!
//! The program that created a project is the creator of its `authorship` block (see [`crate::authorship`]). A file without it
//! (made before the block existed) or made by a program that is not one of these four belongs to nobody.
use std::path::{Path, PathBuf};
use std::process::Command;

/// One of the programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    /// The name, as the authorship block writes it.
    pub name: &'static str,
    /// The name of the program file (Linux, FreeBSD and Windows without `.exe`).
    pub exe: &'static str,
    /// The bundle identifier of macOS.
    pub bundle: &'static str,
}

pub const ALL: [Program; 4] = [
    Program { name: "LightCreator", exe: "lightcreator", bundle: "io.github.michalsarna.lightcreator" },
    Program { name: "MillCreator", exe: "millcreator", bundle: "io.github.michalsarna.millcreator" },
    Program { name: "PenCreator", exe: "pencreator", bundle: "io.github.michalsarna.pencreator" },
    Program { name: "BaseCreator", exe: "basecreator", bundle: "io.github.michalsarna.basecreator" },
];

/// The page of the programs, with their downloads.
pub const PAGE: &str = "https://michalsarna.github.io/creatorapps/";

/// The program called `name` (the case of the letters aside).
pub fn find(name: &str) -> Option<Program> {
    ALL.into_iter().find(|p| p.name.eq_ignore_ascii_case(name.trim()))
}

/// The program that created the project, when it is one of the four and not `this` program: such a project is better opened
/// there. `creator` is the program of the creator of the authorship block.
pub fn other_creator(creator: Option<&str>, this: &str) -> Option<Program> {
    find(creator?).filter(|p| !p.name.eq_ignore_ascii_case(this.trim()))
}

/// The page where `p` can be downloaded: the part of the program on the page of the programs, in Polish for `polish`.
pub fn download_page(p: Program, polish: bool) -> String {
    format!("{PAGE}{}#{}", if polish { "pl/" } else { "" }, p.exe)
}

/// Where `p` is installed on this computer: the `.app` folder on macOS, the program file elsewhere; `None` when it was not
/// found.
pub fn installed(p: Program) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let folder = format!("{}.app", p.name);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let places = [Some(PathBuf::from("/Applications")), home.map(|h| h.join("Applications"))];
        if let Some(found) = places.into_iter().flatten().map(|d| d.join(&folder)).find(|a| a.is_dir()) {
            return Some(found);
        }
        // Elsewhere (a folder of its own): Spotlight knows the program by its identifier.
        let out = Command::new("mdfind").arg(format!("kMDItemCFBundleIdentifier == '{}'", p.bundle)).output().ok()?;
        String::from_utf8_lossy(&out.stdout).lines().map(PathBuf::from).find(|a| a.is_dir())
    }
    #[cfg(windows)]
    {
        let exe = format!("{}.exe", p.exe);
        // The installer writes its folder into the 32-bit part of the registry (it is a 32-bit program).
        let out = Command::new("reg").args(["query", &format!("HKLM\\Software\\{}", p.name), "/v", "InstallDir", "/reg:32"]).output().ok();
        let from_registry = out.and_then(|o| registry_value(&String::from_utf8_lossy(&o.stdout))).map(|d| PathBuf::from(d).join(&exe));
        let program_files = std::env::var_os("ProgramFiles").map(|d| PathBuf::from(d).join(p.name).join(&exe));
        [from_registry, program_files].into_iter().flatten().find(|f| f.is_file())
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).chain(["/usr/bin", "/usr/local/bin"].map(PathBuf::from)).map(|d| d.join(p.exe)).find(|f| f.is_file())
    }
}

/// The value of `reg query … /v Name`: the text after `REG_SZ` (or `REG_EXPAND_SZ`) on its line.
#[cfg_attr(not(windows), allow(dead_code))]
fn registry_value(out: &str) -> Option<String> {
    out.lines().find_map(|l| {
        let (_, value) = l.split_once("REG_SZ").or_else(|| l.split_once("REG_EXPAND_SZ"))?;
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_string())
    })
}

/// Start the program installed at `at` (see [`installed`]) with the file `file`.
pub fn open_with(at: &Path, file: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg("-a").arg(at).arg(file);
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut cmd = {
        let mut c = Command::new(at);
        c.arg(file);
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_of_another_of_the_programs_belongs_there() {
        assert_eq!(other_creator(Some("LightCreator"), "MillCreator").map(|p| p.name), Some("LightCreator"));
        assert_eq!(other_creator(Some(" millcreator "), "PenCreator").map(|p| p.exe), Some("millcreator"));
        // Its own project, a file without a creator and a program that is not one of the four: nothing to say.
        assert_eq!(other_creator(Some("MillCreator"), "MillCreator"), None);
        assert_eq!(other_creator(Some("millcreator"), "MillCreator"), None);
        assert_eq!(other_creator(None, "MillCreator"), None);
        assert_eq!(other_creator(Some("Inkscape"), "MillCreator"), None);
        assert_eq!(other_creator(Some(""), "MillCreator"), None);
    }

    #[test]
    fn the_download_is_the_part_of_the_program_on_the_page() {
        let lc = find("LightCreator").unwrap();
        assert_eq!(download_page(lc, false), "https://michalsarna.github.io/creatorapps/#lightcreator");
        assert_eq!(download_page(find("BaseCreator").unwrap(), true), "https://michalsarna.github.io/creatorapps/pl/#basecreator");
    }

    #[test]
    fn the_folder_comes_from_the_answer_of_the_registry() {
        let out = "\r\nHKEY_LOCAL_MACHINE\\Software\\WOW6432Node\\MillCreator\r\n    InstallDir    REG_SZ    C:\\Program Files\\MillCreator\r\n\r\n";
        assert_eq!(registry_value(out).as_deref(), Some("C:\\Program Files\\MillCreator"));
        assert_eq!(registry_value("ERROR: The system was unable to find the specified registry key or value."), None);
    }

    #[test]
    fn a_program_that_is_not_there_is_not_found() {
        // No program has this name, so none is installed under it.
        let ghost = Program { name: "NoSuchCreator", exe: "no-such-creator-program", bundle: "io.github.michalsarna.no-such-creator" };
        assert_eq!(installed(ghost), None);
    }
}
