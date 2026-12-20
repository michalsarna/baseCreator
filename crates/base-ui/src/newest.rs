//! A channel that keeps only the newest message of each kind. A camera sends pictures of several megabytes ten times a second, and the
//! window takes them when it is drawn: with the screen off, the window minimised or covered nobody would take them for hours, and in an
//! ordinary channel they filled the memory until the system closed the program.
use std::collections::VecDeque;
use std::mem::discriminant;
use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

struct Shared<T> {
    /// What waits (at most one message of each variant of `T`), is the sender there, is the receiver there.
    state: Mutex<(VecDeque<T>, bool, bool)>,
    came: Condvar,
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, (VecDeque<T>, bool, bool)> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The sending end; it belongs to the worker.
pub struct Sender<T>(Arc<Shared<T>>);

/// The receiving end, used like that of `std::sync::mpsc`.
pub struct Receiver<T>(Arc<Shared<T>>);

/// `T` is an enum (a picture or an error): a message takes the place of the one of the same variant that still waits.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let s = Arc::new(Shared { state: Mutex::new((VecDeque::new(), true, true)), came: Condvar::new() });
    (Sender(s.clone()), Receiver(s))
}

impl<T> Sender<T> {
    /// The message comes back when the receiver is gone.
    pub fn send(&self, m: T) -> Result<(), T> {
        let mut s = self.0.lock();
        if !s.2 {
            return Err(m);
        }
        s.0.retain(|old| discriminant(old) != discriminant(&m));
        s.0.push_back(m);
        self.0.came.notify_one();
        Ok(())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.0.lock().1 = false;
        self.0.came.notify_all();
    }
}

impl<T> Receiver<T> {
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        let mut s = self.0.lock();
        match s.0.pop_front() {
            Some(m) => Ok(m),
            None if s.1 => Err(TryRecvError::Empty),
            None => Err(TryRecvError::Disconnected),
        }
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError> {
        let until = Instant::now() + timeout;
        let mut s = self.0.lock();
        loop {
            if let Some(m) = s.0.pop_front() {
                return Ok(m);
            }
            if !s.1 {
                return Err(RecvTimeoutError::Disconnected);
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(RecvTimeoutError::Timeout);
            }
            s = self.0.came.wait_timeout(s, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut s = self.0.lock();
        s.2 = false;
        s.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_of_each_kind_waits() {
        let (tx, rx) = channel::<Result<Vec<u8>, String>>();
        for i in 0..200u8 {
            tx.send(Ok(vec![i; 1000])).unwrap();
        }
        tx.send(Err("lost".into())).unwrap();
        tx.send(Ok(vec![250])).unwrap();
        assert_eq!(rx.0.lock().0.len(), 2, "one picture and one error, however many came");
        assert_eq!(rx.try_recv(), Ok(Err("lost".into())), "in the order they came");
        assert_eq!(rx.try_recv(), Ok(Ok(vec![250])));
        assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
        assert_eq!(rx.recv_timeout(Duration::from_millis(5)), Err(RecvTimeoutError::Timeout));
        drop(tx);
        assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
        let (tx, rx) = channel::<Option<u8>>();
        let t = std::thread::spawn(move || rx.recv_timeout(Duration::from_secs(10)));
        tx.send(Some(7)).ok();
        assert_eq!(t.join().unwrap(), Ok(Some(7)));
        assert!(tx.send(Some(8)).is_err(), "the receiver is gone");
    }
}
