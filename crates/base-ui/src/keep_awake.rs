//! The computer does not go to sleep by itself while a job is sent to the machine. A [`KeepAwake`] is held by the thread that sends:
//! as long as it lives, the system does not sleep for want of use (the screen may still go dark). Closing the lid of a laptop or
//! *Sleep* in the menu of the system still put it to sleep: that is the person's own doing.

/// Holds the sleep of the system off until it is dropped (by the thread that made it).
pub struct KeepAwake {
    #[cfg(target_os = "macos")]
    activity: objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2_foundation::NSObjectProtocol>>,
    #[cfg(target_os = "linux")]
    inhibit: Option<std::process::Child>,
}

impl KeepAwake {
    /// `why` is shown by the tools of the system that list what keeps it awake.
    pub fn start(why: &str) -> KeepAwake {
        #[cfg(target_os = "macos")]
        {
            use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
            // Also keeps the system from slowing the program down while its window is hidden (App Nap).
            let options = NSActivityOptions::UserInitiated | NSActivityOptions::IdleSystemSleepDisabled;
            KeepAwake { activity: NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &NSString::from_str(why)) }
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
            let _ = why;
            // SAFETY: a plain call that sets a flag of this thread.
            unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
            KeepAwake {}
        }
        #[cfg(target_os = "linux")]
        {
            use std::process::{Command, Stdio};
            // It holds as long as `cat` reads from this program, so it also ends when the program does, in whatever way.
            let inhibit = Command::new("systemd-inhibit")
                .args(["--what=idle:sleep", "--mode=block", "--who=Creator apps"])
                .arg(format!("--why={why}"))
                .arg("cat")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
            KeepAwake { inhibit }
        }
        #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
        {
            let _ = why;
            KeepAwake {}
        }
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        // SAFETY: it is the activity that `beginActivityWithOptions_reason` gave.
        unsafe {
            objc2_foundation::NSProcessInfo::processInfo().endActivity(&self.activity)
        };
        #[cfg(windows)]
        // SAFETY: a plain call that clears the flag of this thread.
        unsafe {
            windows_sys::Win32::System::Power::SetThreadExecutionState(windows_sys::Win32::System::Power::ES_CONTINUOUS)
        };
        #[cfg(target_os = "linux")]
        if let Some(mut c) = self.inhibit.take() {
            drop(c.stdin.take());
            // Ends by itself now; a thread waits for it, so that nothing is left behind and the job does not wait.
            std::thread::spawn(move || c.wait());
        }
    }
}

/// Must the computer stay awake now? While lines of a job are left (also when it waits at a pause: the link must live on), and
/// after the last one for as long as the machine still works on what it has, when it was held for a job.
pub fn needed(connected: bool, job_left: bool, held: bool, machine_works: bool) -> bool {
    connected && (job_left || held && machine_works)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_held_for_a_job_until_the_machine_has_done_it() {
        assert!(!needed(true, false, false, true), "a jog alone");
        assert!(needed(true, true, false, false), "a job, also waiting at a pause");
        assert!(needed(true, false, true, true), "all sent, the machine still moves");
        assert!(!needed(true, false, true, false), "done");
        assert!(!needed(false, true, true, true), "the link is lost");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_system_lists_it_while_it_is_held() {
        let why = format!("test {} of keep_awake", std::process::id());
        let listed = || String::from_utf8_lossy(&std::process::Command::new("pmset").args(["-g", "assertions"]).output().unwrap().stdout).contains(&why);
        let k = KeepAwake::start(&why);
        assert!(listed());
        drop(k);
        assert!(!listed());
    }
}
