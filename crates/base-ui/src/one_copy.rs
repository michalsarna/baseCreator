//! One copy of a program at a time. Two copies would write the same settings and recovery files over each other, and both would
//! want the same machine. The first copy holds a lock on a file in its folder; the system lets go of it when the program ends, also
//! after a crash, so nothing is left to clean up. A copy started later leaves the files it was given in the inbox of the first one,
//! which opens them and brings its window to the front, and ends.
//!
//! The lock belongs to the folder of the data, so a copy with a folder of its own (`BASECREATOR_DIR`) is a program of its own.
//! `--mcp` and `--thumbnail` open no window and do not come here.
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How often the first copy looks into its inbox, and a later one for the answer.
const LOOK: Duration = Duration::from_millis(250);
/// How long a later copy waits for the first one to take what it left.
const ANSWER: Duration = Duration::from_secs(10);
/// How long it stays after that, to see whether the first one was just ending: then it starts itself.
const ENDING: Duration = Duration::from_secs(2);

/// This is the only copy; keep it until the program ends.
pub struct OneCopy {
    /// `None` where the folder cannot lock files: the program starts all the same.
    _lock: Option<File>,
    over: Arc<AtomicBool>,
}

impl Drop for OneCopy {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
    }
}

enum Entry {
    First(OneCopy),
    /// The copy that runs took the files.
    HandedOver,
    /// A copy runs and does not take them.
    NoAnswer,
}

/// Call it in `main`, before the window. `None`: the program runs already and has been given the files of the command line; end now.
pub fn start(name: &str, settings: &Path) -> Option<OneCopy> {
    let dir = settings.parent().unwrap_or(Path::new("."));
    // The other copy has its own current folder.
    let files = std::env::args_os().skip(1).map(PathBuf::from).map(|p| std::path::absolute(&p).unwrap_or(p)).collect();
    let taken = |files: Vec<PathBuf>| {
        crate::open_files::push(files);
        crate::open_files::come_to_front();
    };
    match enter(dir, files, ANSWER, ENDING, taken) {
        Entry::First(one) => Some(one),
        Entry::HandedOver => None,
        Entry::NoAnswer => {
            eprintln!("{name} is already running and does not answer");
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Warning)
                .set_title(format!("{name} is already running"))
                .set_description(format!("{name} is already running, but it does not answer. Wait until it has finished what it is doing, or close it, and start it again."))
                .show();
            None
        }
    }
}

fn enter(dir: &Path, files: Vec<PathBuf>, answer: Duration, ending: Duration, taken: impl Fn(Vec<PathBuf>) + Send + 'static) -> Entry {
    let inbox = dir.join("open-requests");
    let lock = match lock(dir) {
        Lock::Got(f) => return first(f, inbox, taken),
        Lock::Unknown => return Entry::First(OneCopy { _lock: None, over: Arc::default() }),
        Lock::Held(f) => f,
    };
    allow_to_front();
    let Ok(request) = leave(&inbox, &files) else { return Entry::NoAnswer };
    let mut until = Instant::now() + answer;
    let mut there = true;
    loop {
        // The first copy ended (or was ending when it was asked): this one takes its place, with its own files.
        if lock.try_lock().is_ok() {
            let _ = std::fs::remove_file(&request);
            return first(lock, inbox, taken);
        }
        if there && !request.exists() {
            there = false;
            until = Instant::now() + ending;
        }
        if Instant::now() >= until {
            let _ = std::fs::remove_file(&request);
            return if there { Entry::NoAnswer } else { Entry::HandedOver };
        }
        std::thread::sleep(LOOK.min(ending / 4));
    }
}

enum Lock {
    Got(File),
    Held(File),
    /// The folder cannot be written, or its disk knows no locks.
    Unknown,
}

fn lock(dir: &Path) -> Lock {
    let _ = std::fs::create_dir_all(dir);
    let Ok(f) = File::options().create(true).truncate(false).write(true).open(dir.join("running.lock")) else { return Lock::Unknown };
    match f.try_lock() {
        Ok(()) => Lock::Got(f),
        Err(TryLockError::WouldBlock) => Lock::Held(f),
        Err(TryLockError::Error(_)) => Lock::Unknown,
    }
}

/// The first copy: it looks into the inbox until it ends.
fn first(lock: File, inbox: PathBuf, taken: impl Fn(Vec<PathBuf>) + Send + 'static) -> Entry {
    // What was left for a copy that is gone: nobody waits for it any more.
    for p in requests(&inbox) {
        if p.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > ANSWER)) {
            let _ = std::fs::remove_file(p);
        }
    }
    let over = Arc::new(AtomicBool::new(false));
    let end = over.clone();
    std::thread::spawn(move || {
        while !end.load(Ordering::Relaxed) {
            for p in requests(&inbox) {
                let files = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                // Taking it away is the answer; one that cannot be taken away would be opened again and again.
                if std::fs::remove_file(&p).is_ok() {
                    taken(files);
                }
            }
            std::thread::sleep(LOOK);
        }
    });
    Entry::First(OneCopy { _lock: Some(lock), over })
}

/// The requests in the inbox, the oldest first.
fn requests(inbox: &Path) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(inbox) else { return vec![] };
    let mut all: Vec<PathBuf> = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    all.sort();
    all
}

/// Put a request into the inbox, whole at once.
fn leave(inbox: &Path, files: &[PathBuf]) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(inbox)?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let request = inbox.join(format!("{now:032}-{}.json", std::process::id()));
    let part = request.with_extension("part");
    std::fs::write(&part, serde_json::to_vec(files)?)?;
    std::fs::rename(&part, &request)?;
    Ok(request)
}

/// Windows lets only the program the person has just started put a window in front: this one passes that right on.
fn allow_to_front() {
    #[cfg(windows)]
    // SAFETY: a call without pointers.
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(windows_sys::Win32::UI::WindowsAndMessaging::ASFW_ANY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, channel};

    const SHORT: Duration = Duration::from_millis(1500);

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("one-copy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn come(dir: &Path, files: &[&str]) -> (Entry, Receiver<Vec<PathBuf>>) {
        let (tx, rx) = channel();
        (enter(dir, files.iter().map(PathBuf::from).collect(), SHORT, Duration::from_millis(300), move |f| tx.send(f).unwrap_or_default()), rx)
    }

    #[test]
    fn a_second_copy_hands_its_files_over_and_ends_and_the_next_one_after_the_first_starts() {
        let dir = folder("hand");
        let (one, got) = come(&dir, &[]);
        let Entry::First(one) = one else { panic!("the first copy starts") };
        assert!(matches!(come(&dir, &["/a b.cre", "/ż.cre"]).0, Entry::HandedOver));
        assert_eq!(got.recv_timeout(SHORT).unwrap(), [PathBuf::from("/a b.cre"), PathBuf::from("/ż.cre")]);
        // Started without a file: only the window comes to the front.
        assert!(matches!(come(&dir, &[]).0, Entry::HandedOver));
        assert_eq!(got.recv_timeout(SHORT).unwrap(), Vec::<PathBuf>::new());
        assert!(requests(&dir.join("open-requests")).is_empty());
        drop(one);
        assert!(matches!(come(&dir, &[]).0, Entry::First(_)));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_copy_that_does_not_answer_is_told_from_one_that_is_just_ending() {
        let dir = folder("ending");
        std::fs::create_dir_all(&dir).unwrap();
        // Held by a program that looks into no inbox.
        let Lock::Got(held) = lock(&dir) else { panic!() };
        assert!(matches!(come(&dir, &["/a.cre"]).0, Entry::NoAnswer));
        assert!(requests(&dir.join("open-requests")).is_empty(), "the request is taken back");
        let end = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(held);
        });
        assert!(matches!(come(&dir, &["/a.cre"]).0, Entry::First(_)), "it takes the place of the one that ended");
        end.join().unwrap();
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn programs_with_folders_of_their_own_run_side_by_side() {
        let (a, b) = (folder("a"), folder("b"));
        let (one, two) = (come(&a, &[]).0, come(&b, &[]).0);
        assert!(matches!((&one, &two), (Entry::First(_), Entry::First(_))));
        std::fs::remove_dir_all(a).ok();
        std::fs::remove_dir_all(b).ok();
    }
}
