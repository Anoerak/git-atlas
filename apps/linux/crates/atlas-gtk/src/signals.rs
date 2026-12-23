//! SIGTERM, SIGINT and SIGHUP end the app the way Quit does, so that the feed says it stopped and the open repositories are kept.
//! A login session sends SIGTERM when it ends. A second signal ends the process at once.

use std::cell::RefCell;
use std::io::Read;
use std::os::fd::FromRawFd;
use std::sync::atomic::{AtomicI32, Ordering};

use gtk::glib;

static WRITE_END: AtomicI32 = AtomicI32::new(-1);

thread_local! {
    static QUIT: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

extern "C" fn note(_signal: libc::c_int) {
    let fd = WRITE_END.load(Ordering::Relaxed);
    if fd >= 0 {
        // SAFETY: write is async-signal-safe, and the byte means nothing.
        unsafe { libc::write(fd, [1u8].as_ptr().cast(), 1) };
    }
}

/// Calls `on_quit` on the main thread when the process is asked to end. Call it from the main thread, once.
pub fn quit_on_signal(on_quit: impl Fn() + 'static) -> Result<(), String> {
    QUIT.with(|quit| *quit.borrow_mut() = Some(Box::new(on_quit)));
    install(&[libc::SIGTERM, libc::SIGINT, libc::SIGHUP], || {
        glib::MainContext::default().invoke(|| {
            QUIT.with(|quit| {
                if let Some(quit) = quit.borrow().as_ref() {
                    quit();
                }
            });
        });
    })
}

// A handler may do almost nothing, so it writes a byte to a pipe and a thread of ours does the rest. The pipe is not inherited by the
// git processes the app starts.
fn install(signals: &[libc::c_int], on_signal: impl Fn() + Send + 'static) -> Result<(), String> {
    let mut ends = [0 as libc::c_int; 2];
    // SAFETY: `ends` has room for the two descriptors pipe2 writes.
    if unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    if WRITE_END.compare_exchange(-1, ends[1], Ordering::SeqCst, Ordering::SeqCst).is_err() {
        // SAFETY: both descriptors were just made here and nothing else holds them.
        unsafe {
            libc::close(ends[0]);
            libc::close(ends[1]);
        }
        return Err("the signals are already handled".into());
    }
    // SAFETY: the read end was just made here and this file is its only owner.
    let mut reader = unsafe { std::fs::File::from_raw_fd(ends[0]) };
    let signals_owned = signals.to_vec();
    std::thread::Builder::new()
        .name("signals".into())
        .spawn(move || {
            let mut byte = [0u8; 1];
            loop {
                match reader.read(&mut byte) {
                    Ok(1) => break,
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    _ => return,
                }
            }
            // The next one of these is not waited for.
            for signal in signals_owned {
                // SAFETY: restoring the default action of a signal number.
                unsafe { libc::signal(signal, libc::SIG_DFL) };
            }
            on_signal();
        })
        .map_err(|error| error.to_string())?;
    for &signal in signals {
        // SAFETY: a zeroed sigaction is valid to fill in, and `note` does only what a handler may.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = note as extern "C" fn(libc::c_int) as usize;
            action.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            if libc::sigaction(signal, &action, std::ptr::null_mut()) != 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_signal_reaches_the_callback_once_and_the_next_one_is_left_to_the_system() {
        let (sender, receiver) = mpsc::channel();
        install(&[libc::SIGUSR1], move || sender.send(()).expect("a listener")).expect("installed");
        // SAFETY: raising a signal this test has just given a handler.
        unsafe { libc::raise(libc::SIGUSR1) };
        receiver.recv_timeout(Duration::from_secs(5)).expect("the callback ran");
        // The default action of SIGUSR1 is back, which no test can raise, so the proof is the answer of the system.
        let mut now: libc::sigaction = unsafe { std::mem::zeroed() };
        // SAFETY: reading the current action of a signal into a sigaction.
        unsafe { libc::sigaction(libc::SIGUSR1, std::ptr::null(), &mut now) };
        assert_eq!(now.sa_sigaction, libc::SIG_DFL, "the second signal is not caught");
        assert!(receiver.try_recv().is_err(), "the callback ran once");
    }
}
