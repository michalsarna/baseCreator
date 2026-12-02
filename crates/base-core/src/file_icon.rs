//! The icon of a project file outside the programs (the Finder of macOS, the file browsers of Linux): the icon of the program that
//! created the project, the creator of its `authorship` block (LightCreator, MillCreator, PenCreator or BaseCreator). The picture
//! of the drawing ([`crate::thumbnail`]) stays for the start screen of the programs only.
//!
//! A protected project keeps its authorship inside the encryption: it gets no icon of its own (the icon of the kind of file stays).
//! The icons are copies of `assets/icons/icon-512.png` of each program.

const ICONS: [(&str, &[u8]); 4] = [
    ("LightCreator", include_bytes!("../assets/program-icons/lightcreator.png")),
    ("MillCreator", include_bytes!("../assets/program-icons/millcreator.png")),
    ("PenCreator", include_bytes!("../assets/program-icons/pencreator.png")),
    ("BaseCreator", include_bytes!("../assets/program-icons/basecreator.png")),
];

/// The icon (PNG, 512 pixels) of the program named `program`, the case of the letters aside; `None` for another program.
pub fn program_icon(program: &str) -> Option<&'static [u8]> {
    ICONS.iter().find(|(n, _)| n.eq_ignore_ascii_case(program.trim())).map(|(_, png)| *png)
}

/// The program that created the project in `text`; `None` for a protected project, a project without authorship and anything that
/// is not a project.
pub fn creator_of_text(text: &str) -> Option<String> {
    if crate::protect::is_sealed(text) {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let program = v.get("authorship")?.get("creator")?.get("program")?.as_str()?.trim();
    (!program.is_empty()).then(|| program.to_string())
}

/// The icon of the project file at `path`: that of the program that created it, when it is one of the programs.
pub fn of_file(path: &std::path::Path) -> Option<&'static [u8]> {
    let text = std::fs::read_to_string(path).ok()?;
    program_icon(&creator_of_text(&text)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authorship::Signer;
    use crate::project::Project;

    fn saved_by(program: &str) -> String {
        let mut p = Project::default();
        p.authorship.stamp(Signer { name: "", email: "", other: "", program, version: "v1" }, 1_700_000_000, false);
        p.to_json()
    }

    #[test]
    fn the_icon_is_that_of_the_program_that_created_the_project() {
        for name in ["LightCreator", "MillCreator", "PenCreator", "BaseCreator"] {
            let text = saved_by(name);
            assert_eq!(creator_of_text(&text).as_deref(), Some(name));
            let png = program_icon(name).unwrap();
            assert!(png.starts_with(b"\x89PNG"), "{name}");
        }
        assert_ne!(program_icon("LightCreator"), program_icon("MillCreator"), "each program its own icon");
        assert_eq!(program_icon("lightcreator"), program_icon("LightCreator"));
        // A later save by another program keeps the creator.
        let mut p = Project::from_json(&saved_by("PenCreator")).unwrap();
        p.authorship.stamp(Signer { name: "", email: "", other: "", program: "BaseCreator", version: "v1" }, 1_700_000_500, false);
        assert_eq!(creator_of_text(&p.to_json()).as_deref(), Some("PenCreator"));
    }

    #[test]
    fn no_icon_without_a_known_creator() {
        assert!(program_icon("SolidCraft").is_none());
        assert!(creator_of_text(&Project::default().to_json()).is_none(), "never saved: no creator");
        assert!(creator_of_text("not json").is_none());
        let lock = crate::protect::Protection::with_kdf(&crate::protect::random_password(), None, crate::protect::Kdf { m_kib: 8 * 1024, t: 1, p: 1 }).unwrap();
        let sealed = lock.seal(&saved_by("LightCreator"));
        assert!(creator_of_text(&sealed).is_none(), "a protected project shows nothing of itself");
    }
}
