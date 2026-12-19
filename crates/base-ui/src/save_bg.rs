//! Saving a project to the file it has, without holding the window up: the text is made and written by a thread of its own, and
//! the person hears of it only when it failed. The program keeps the project unsaved until the result comes ([`Saver::poll`] in
//! every frame), and waits for it ([`Saver::finish`]) before anything that has to know: closing a tab or the program, going to
//! another tab, opening a file.
use crate::i18n::{tr, trf};
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

/// What kind of saving it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The person said *Save*.
    ByHand,
    /// The automatic saving into the file of the project.
    Auto,
    /// The automatic saving of a project without a name, into its recovery file.
    Recovery,
}

/// A saving that is done, or has failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The slot of the tab that was saved, and the revision of its project then: what was changed since is not in the file.
    pub slot: usize,
    pub rev: u64,
    pub path: PathBuf,
    pub kind: Kind,
    pub result: Result<(), String>,
}

struct Job {
    path: PathBuf,
    kind: Kind,
    make: Box<dyn FnOnce() -> String + Send>,
}

/// The savings of a program, one after another in the order they were asked for, so an older one never comes after a newer.
#[derive(Default)]
pub struct Saver {
    link: Option<(Sender<Job>, Receiver<Result<(), String>>)>,
    waiting: VecDeque<Saved>,
    /// The failure on the screen: the name of the file and the lines about it.
    failure: Option<(String, Vec<String>)>,
    /// The files whose automatic saving failed and the person knows it: told once, until it works again.
    told: HashSet<PathBuf>,
}

/// Write the file of a project.
fn write(path: &Path, kind: Kind, text: &str) -> Result<(), String> {
    if kind == Kind::ByHand {
        // In place, as ever: a file that must not be written to says so.
        std::fs::write(path, text).map_err(|e| e.to_string())?;
    } else {
        base_core::autosave::write_atomic(path, text)?;
    }
    if kind != Kind::Recovery {
        crate::start::set_file_icon(path);
    }
    Ok(())
}

impl Saver {
    /// Save in the background: `make` gives the text of the project (it runs in the thread too).
    pub fn start(&mut self, slot: usize, rev: u64, path: &Path, kind: Kind, make: impl FnOnce() -> String + Send + 'static) {
        let (tx, _) = self.link.get_or_insert_with(|| {
            let (tx, jobs) = channel::<Job>();
            let (done, rx) = channel();
            std::thread::spawn(move || {
                for j in jobs {
                    // An error inside must not take the thread, and the answer, with it.
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| write(&j.path, j.kind, &(j.make)())));
                    if done.send(r.unwrap_or_else(|_| Err("the project could not be written down".into()))).is_err() {
                        break;
                    }
                }
            });
            (tx, rx)
        });
        let _ = tx.send(Job { path: path.to_path_buf(), kind, make: Box::new(make) });
        self.waiting.push_back(Saved { slot, rev, path: path.to_path_buf(), kind, result: Ok(()) });
    }

    /// Is a saving of the tab `slot` on its way?
    pub fn saving(&self, slot: usize) -> bool {
        self.waiting.iter().any(|w| w.slot == slot)
    }

    pub fn busy(&self) -> bool {
        !self.waiting.is_empty()
    }

    fn take(&mut self, wait: bool) -> Option<Saved> {
        let rx = &self.link.as_ref()?.1;
        self.waiting.front()?;
        let result = if wait { rx.recv().unwrap_or_else(|e| Err(e.to_string())) } else { rx.try_recv().ok()? };
        let s = Saved { result, ..self.waiting.pop_front()? };
        match &s.result {
            Ok(()) => {
                self.told.remove(&s.path);
            }
            Err(e) => {
                // The automatic saving tries again and again: it is told the first time only.
                if self.told.insert(s.path.clone()) || s.kind == Kind::ByHand {
                    self.failed(&s.path, e);
                }
            }
        }
        Some(s)
    }

    /// What is done by now; call it in every frame.
    pub fn poll(&mut self, ctx: &egui::Context) -> Vec<Saved> {
        let v = std::iter::from_fn(|| self.take(false)).collect();
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        v
    }

    /// Wait for everything that is on its way.
    pub fn finish(&mut self) -> Vec<Saved> {
        std::iter::from_fn(|| self.take(true)).collect()
    }

    /// Show that the file could not be saved (also of a saving that was not made here, under a new name).
    pub fn failed(&mut self, path: &Path, why: &str) {
        let name = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());
        self.failure = Some((name, vec![why.to_string(), path.display().to_string()]));
    }

    /// The message about a failure, while there is one; call it in every frame.
    pub fn window(&mut self, ctx: &egui::Context) {
        let Some((name, lines)) = &self.failure else { return };
        if crate::window::warning(ctx, "save_failed", &trf("Save failed: {}", &[name]), lines, tr("Close")) {
            self.failure = None;
        }
    }

    /// The file whose failure is on the screen.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_ref().map(|(name, _)| name.as_str())
    }
}

/// The program goes away: what is on its way is written first.
impl Drop for Saver {
    fn drop(&mut self) {
        self.finish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("base_save_bg_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn it_is_written_without_waiting_in_order_and_says_which_revision() {
        let d = dir("order");
        let f = d.join("a.cre");
        let mut s = Saver::default();
        let (go, gate) = channel::<()>();
        s.start(2, 7, &f, Kind::ByHand, move || {
            let _ = gate.recv_timeout(Duration::from_secs(10));
            "one".into()
        });
        s.start(2, 8, &f, Kind::Auto, || "two".into());
        assert!(s.saving(2) && !s.saving(0));
        assert!(s.poll(&egui::Context::default()).is_empty() && !f.exists(), "the window goes on meanwhile");
        go.send(()).unwrap();
        let done = s.finish();
        assert_eq!(done.iter().map(|x| (x.slot, x.rev, x.kind, x.result.is_ok())).collect::<Vec<_>>(), vec![(2, 7, Kind::ByHand, true), (2, 8, Kind::Auto, true)]);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "two", "the newer one last");
        assert!(!s.busy() && s.failure().is_none(), "nothing is told when it went well");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_failure_is_shown_and_one_of_the_automatic_saving_only_once() {
        let d = dir("fail");
        // A folder stands where the file should be.
        let f = d.join("b.cre");
        std::fs::create_dir_all(f.join("x")).unwrap();
        let mut s = Saver::default();
        s.start(0, 1, &f, Kind::Auto, String::new);
        assert!(s.finish()[0].result.is_err());
        assert_eq!(s.failure(), Some("b.cre"));
        s.failure = None;
        s.start(0, 1, &f, Kind::Auto, String::new);
        s.finish();
        assert_eq!(s.failure(), None, "known already");
        s.start(0, 1, &f, Kind::ByHand, String::new);
        s.finish();
        assert_eq!(s.failure(), Some("b.cre"), "asked for by hand: told every time");
        s.start(0, 1, &d.join("c.cre"), Kind::ByHand, || panic!("made to fail"));
        assert!(s.finish()[0].result.is_err(), "and the thread lives on");
        s.start(0, 1, &d.join("c.cre"), Kind::ByHand, || "c".into());
        assert!(s.finish()[0].result.is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn what_is_on_its_way_is_written_before_the_program_goes() {
        let d = dir("drop");
        let f = d.join("d.cre");
        let mut s = Saver::default();
        s.start(0, 1, &f, Kind::ByHand, || {
            std::thread::sleep(Duration::from_millis(100));
            "late".into()
        });
        drop(s);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "late");
        let _ = std::fs::remove_dir_all(&d);
    }
}
