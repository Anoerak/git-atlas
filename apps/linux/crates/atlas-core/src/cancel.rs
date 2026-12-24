use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::process::signal_group;

#[derive(Debug, Default)]
struct Shared {
    flag: AtomicBool,
    // The process groups of the runs that hold this token and are going, so that `cancel` can stop them at once.
    groups: Mutex<Vec<libc::pid_t>>,
}

impl Shared {
    fn groups(&self) -> MutexGuard<'_, Vec<libc::pid_t>> {
        self.groups.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Shared flag that stops the git runs holding it. Clones share the flag, and one token can cover several runs.
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<Shared>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the flag and tells the runs that are going to stop. They are signalled here, not only when each run next looks at the flag:
    /// a program that ends right after cancelling (the last window closing) would be gone before that look, and a fetch that waits on
    /// a dead connection would stay behind with no timeout to end it.
    pub fn cancel(&self) {
        self.0.flag.store(true, Ordering::SeqCst);
        for pid in self.0.groups().iter() {
            signal_group(*pid, libc::SIGTERM);
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.flag.load(Ordering::SeqCst)
    }

    /// Records the group of a run that has started. The leader must not be reaped before the returned guard is released.
    pub(crate) fn enlist(&self, pid: libc::pid_t) -> Enlisted {
        self.0.groups().push(pid);
        Enlisted { token: self.clone(), pid, listed: true }
    }
}

pub(crate) struct Enlisted {
    token: CancelToken,
    pid: libc::pid_t,
    listed: bool,
}

impl Enlisted {
    /// Takes the group off the list. After this returns `cancel` no longer signals it, so the leader can be reaped and its pid reused.
    pub(crate) fn release(&mut self) {
        if std::mem::take(&mut self.listed) {
            self.token.0.groups().retain(|pid| *pid != self.pid);
        }
    }
}

impl Drop for Enlisted {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt;
    use std::process::Command;

    use super::*;

    #[test]
    fn cancel_signals_a_listed_group_by_itself_and_not_one_that_was_released() {
        let spawn = || {
            let mut command = Command::new("sleep");
            command.arg("30").process_group(0);
            command.spawn().expect("sleep")
        };
        let token = CancelToken::new();
        let (mut listed, mut released) = (spawn(), spawn());
        let mut guard = token.enlist(listed.id() as libc::pid_t);
        token.enlist(released.id() as libc::pid_t).release();
        token.cancel();
        // No supervisor runs here: only `cancel` can have sent the signal.
        let status = listed.wait().expect("wait");
        assert_eq!(std::os::unix::process::ExitStatusExt::signal(&status), Some(libc::SIGTERM));
        assert!(released.try_wait().expect("try_wait").is_none(), "a group that was released is left alone");
        guard.release();
        released.kill().expect("kill");
        released.wait().expect("wait");
    }
}
