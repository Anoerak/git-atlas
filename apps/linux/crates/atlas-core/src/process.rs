//! One run of a child process: its own session and process group, output read on threads, a supervisor loop that applies the timeout,
//! the cancel token and the output cap, and a bounded wait for the readers.
//!
//! Stopping sends SIGTERM to the whole group so git can remove its lock files, then SIGKILL if the group is still there after
//! `TERM_GRACE`. The group matters: an alias or hook that spawns a child leaves that child holding the pipes after git dies,
//! and a reader blocked on them would never finish.

use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::cancel::CancelToken;
use crate::git_error::Failure;

pub const MAX_OUTPUT_BYTES: usize = 64 * 1024 * 1024;
const TERM_GRACE: Duration = Duration::from_secs(2);
const READER_GRACE: Duration = Duration::from_secs(1);
const CANCEL_TICK: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, PartialEq)]
enum Stream {
    Out,
    Err,
}

enum Msg {
    Data(Stream, Vec<u8>),
    End(Stream),
    Exit,
}

pub struct Finished {
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub stop: Option<Failure>,
}

pub(crate) fn signal_group(pid: libc::pid_t, signal: libc::c_int) {
    // SAFETY: kill has no memory effects. The leader is waited for with WNOWAIT and reaped only by `execute`, so the pid, and with
    // it the group id, cannot have been reused while this runs.
    unsafe { libc::kill(-pid, signal) };
}

// Returns when the child has exited, without reaping it: the zombie keeps the pid reserved until `execute` calls wait.
fn wait_exit(pid: libc::pid_t) {
    // SAFETY: an all-zero siginfo_t is a valid value, and waitid writes only into it.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    while unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, libc::WEXITED | libc::WNOWAIT) } != 0
        && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
    {}
}

fn pump(mut source: impl Read + Send + 'static, stream: Stream, tx: Sender<Msg>) {
    thread::spawn(move || {
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            match source.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(Msg::Data(stream, buffer[..n].to_vec())).is_err() {
                        return;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = tx.send(Msg::End(stream));
    });
}

struct Run {
    pid: libc::pid_t,
    out: Vec<u8>,
    err: Vec<u8>,
    out_open: bool,
    err_open: bool,
    exited: bool,
    stop: Option<Failure>,
    kill_at: Option<Instant>,
    abandon_at: Option<Instant>,
}

impl Run {
    fn done(&self) -> bool {
        self.exited && !self.out_open && !self.err_open
    }

    fn abandon_within(&mut self, now: Instant) {
        let at = now + READER_GRACE;
        self.abandon_at = Some(self.abandon_at.map_or(at, |old| old.min(at)));
    }

    fn stop(&mut self, why: Failure, now: Instant) {
        self.stop = Some(why);
        if !self.exited {
            signal_group(self.pid, libc::SIGTERM);
            self.kill_at = Some(now + TERM_GRACE);
        }
    }

    fn take(&mut self, msg: Msg, now: Instant) {
        match msg {
            Msg::Exit => {
                self.exited = true;
                self.kill_at = None;
                self.abandon_within(now);
            }
            Msg::End(Stream::Out) => self.out_open = false,
            Msg::End(Stream::Err) => self.err_open = false,
            Msg::Data(stream, chunk) => {
                let buffer = if stream == Stream::Out { &mut self.out } else { &mut self.err };
                if self.stop != Some(Failure::TooMuchOutput) {
                    buffer.extend_from_slice(&chunk);
                }
                if buffer.len() > MAX_OUTPUT_BYTES && self.stop.is_none() {
                    self.stop(Failure::TooMuchOutput, now);
                }
            }
        }
    }

    fn escalate(&mut self, now: Instant) {
        if self.kill_at.is_some_and(|at| now >= at) {
            self.kill_at = None;
            signal_group(self.pid, libc::SIGKILL);
            self.abandon_within(now);
        }
    }

    fn wake(&self, now: Instant, deadline: Option<Instant>, watching: bool) -> Duration {
        let tick = (watching && self.stop.is_none() && !self.exited).then(|| now + CANCEL_TICK);
        let limit = if self.stop.is_none() && !self.exited { deadline } else { None };
        let next = [limit, tick, self.kill_at, self.abandon_at].into_iter().flatten().min();
        next.map_or(Duration::from_secs(3600), |at| at.saturating_duration_since(now))
    }
}

pub fn execute(
    mut command: Command,
    input: Option<Vec<u8>>,
    timeout: Option<Duration>,
    cancel: Option<&CancelToken>,
) -> io::Result<Finished> {
    if cancel.is_some_and(CancelToken::is_cancelled) {
        return Ok(Finished { code: None, stdout: Vec::new(), stderr: Vec::new(), stop: Some(Failure::Cancelled) });
    }
    command.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() });
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    // A session of its own, which is also a group of its own. With no controlling terminal a prompt on /dev/tty (an ssh passphrase, a
    // hook) fails at once; in the group of a program started from a terminal it would stop the run with SIGTTIN and nothing would end it.
    // SAFETY: setsid is async-signal-safe and allocates nothing, which is all that may run between fork and exec.
    unsafe {
        command.pre_exec(|| if libc::setsid() < 0 { Err(io::Error::last_os_error()) } else { Ok(()) });
    }
    let mut child = command.spawn()?;
    let pid = child.id() as libc::pid_t;
    // From here a cancel signals the group itself; the guard is released before the leader is reaped.
    let mut listed = cancel.map(|token| token.enlist(pid));

    let (tx, rx) = mpsc::channel();
    pump(child.stdout.take().expect("piped"), Stream::Out, tx.clone());
    pump(child.stderr.take().expect("piped"), Stream::Err, tx.clone());
    // A git that exits before it reads its input makes the write fail with EPIPE; the runtime ignores SIGPIPE, so that is all.
    if let (Some(data), Some(mut pipe)) = (input, child.stdin.take()) {
        thread::spawn(move || {
            let _ = pipe.write_all(&data);
        });
    }
    let exit_tx = tx.clone();
    thread::spawn(move || {
        wait_exit(pid);
        let _ = exit_tx.send(Msg::Exit);
    });
    drop(tx);

    let mut run = Run {
        pid,
        out: Vec::new(),
        err: Vec::new(),
        out_open: true,
        err_open: true,
        exited: false,
        stop: None,
        kill_at: None,
        abandon_at: None,
    };
    let deadline = timeout.map(|limit| Instant::now() + limit);
    while !run.done() {
        let now = Instant::now();
        if run.stop.is_none() && !run.exited {
            if deadline.is_some_and(|at| now >= at) {
                run.stop(Failure::TimedOut, now);
            } else if cancel.is_some_and(CancelToken::is_cancelled) {
                run.stop(Failure::Cancelled, now);
            }
        }
        run.escalate(now);
        if run.abandon_at.is_some_and(|at| now >= at) {
            break;
        }
        match rx.recv_timeout(run.wake(now, deadline, cancel.is_some())) {
            Ok(msg) => run.take(msg, Instant::now()),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    if let Some(listed) = listed.as_mut() {
        listed.release();
    }
    let code = if run.exited { child.wait().ok().and_then(|status| status.code()) } else { None };
    // A cancel signals the group itself, so the run can end before the loop looks at the flag. One that did not succeed was stopped by it.
    let stop = match run.stop {
        None if code != Some(0) && cancel.is_some_and(CancelToken::is_cancelled) => Some(Failure::Cancelled),
        other => other,
    };
    Ok(Finished { code, stdout: run.out, stderr: run.err, stop })
}
