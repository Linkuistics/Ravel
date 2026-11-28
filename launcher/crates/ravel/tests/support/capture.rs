//! A resolver that a fixture stops with SIGSTOP during the capture of a skill
//! source, so that a delay or a signal acts during capture.
//!
//! The fixture confirms the stop before it examines the staging, and it tries
//! again when the stop missed the capture.
use std::fs;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// The skill cache, relative to the home directory.
pub const CACHE: &str = ".cache/ravel/skills/v1";

/// The sorted names in the directory `directory` of the skill cache of
/// `home`. A missing directory holds no names.
pub fn cache_names(home: &Path, directory: &str) -> Vec<String> {
    match fs::read_dir(home.join(CACHE).join(directory)) {
        Err(_) => Vec::new(),
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
    }
}

/// Start the command that `command` builds, and stop it with SIGSTOP while
/// its capture staging in the cache of `home` exists and holds no manifest.
/// Capture writes its manifest only at its end.
///
/// The staging is examined only after `waitpid` reports the stop, so the
/// resolver cannot write or rename while the fixture looks. A stop that
/// misses the capture, or a resolver that ends before the fixture sees it,
/// kills that resolver and resets the cache. Then the fixture tries again,
/// within a bound of attempts.
pub fn stopped_in_capture(home: &Path, command: impl Fn() -> Command) -> Stopped {
    const ATTEMPTS: usize = 5;
    let staging = home.join(CACHE).join("staging");
    let started = Instant::now();
    let mut missed = Vec::new();
    for _ in 0..ATTEMPTS {
        let mut child = Stopped::spawn(command());
        let capture = loop {
            let capturing = fs::read_dir(&staging).ok().and_then(|entries| {
                entries
                    .filter_map(Result::ok)
                    .find(|entry| entry.file_name().to_string_lossy().starts_with("capture-"))
            });
            if let Some(entry) = capturing {
                child.signal(libc::SIGSTOP);
                if child.confirm_stop() {
                    break Some(entry.path());
                }
                missed.push("the resolver ended before its stop".to_owned());
                break None;
            }
            if let Some(status) = child.ended() {
                missed.push(format!("the resolver ended first: {status}"));
                break None;
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "no capture began; missed: {missed:?}"
            );
            thread::sleep(Duration::from_micros(200));
        };
        match capture {
            Some(capture)
                if capture.is_dir()
                    && !capture.join("manifest").exists()
                    && cache_names(home, "snapshots").is_empty() =>
            {
                return child;
            }
            Some(_) => missed.push("the stop came after the capture".to_owned()),
            None => {}
        }
        drop(child);
        reset_cache(home);
    }
    panic!("no stop came during a capture in {ATTEMPTS} attempts: {missed:?}");
}

/// Remove the cache of `home`, whose snapshots are read-only.
fn reset_cache(home: &Path) {
    let cache = home.join(".cache");
    if cache.exists() {
        let _ = Command::new("chmod")
            .arg("-R")
            .arg("u+w")
            .arg(&cache)
            .status();
        fs::remove_dir_all(&cache).unwrap();
    }
}

/// A resolver process that a fixture controls with signals. It is killed and
/// reaped on every path that does not collect it, also when a test fails.
pub struct Stopped {
    child: Child,
    /// The process was reaped, so its process ID can name another process.
    reaped: bool,
}

impl Stopped {
    fn spawn(mut command: Command) -> Self {
        let child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Stopped {
            child,
            reaped: false,
        }
    }

    fn pid(&self) -> libc::pid_t {
        assert!(!self.reaped, "the resolver was reaped");
        libc::pid_t::try_from(self.child.id()).unwrap()
    }

    pub fn signal(&self, number: libc::c_int) {
        // SAFETY: the child is not reaped yet, so its process ID is still its own.
        assert_eq!(unsafe { libc::kill(self.pid(), number) }, 0);
    }

    /// The status of a resolver that ended, which reaps it.
    fn ended(&mut self) -> Option<std::process::ExitStatus> {
        let status = self.child.try_wait().unwrap();
        self.reaped |= status.is_some();
        status
    }

    /// Wait until the process is stopped. False when it ended instead, which
    /// reaps it.
    fn confirm_stop(&mut self) -> bool {
        let pid = self.pid();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let mut status = 0;
            // SAFETY: `pid` is the unreaped child, and `status` is a valid
            // destination.
            let waited =
                unsafe { libc::waitpid(pid, &mut status, libc::WUNTRACED | libc::WNOHANG) };
            if waited == pid {
                if libc::WIFSTOPPED(status) {
                    return true;
                }
                self.reaped = true;
                return false;
            }
            if waited < 0 {
                let error = std::io::Error::last_os_error();
                assert_eq!(error.kind(), std::io::ErrorKind::Interrupted, "{error}");
            }
            assert!(Instant::now() < deadline, "the resolver did not stop");
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// Continue the process, and collect it and its output within 60 seconds.
    pub fn finish(mut self) -> Output {
        self.signal(libc::SIGCONT);
        let mut stdout = self.child.stdout.take().unwrap();
        let mut stderr = self.child.stderr.take().unwrap();
        let out = thread::spawn(move || {
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut stdout, &mut bytes).map(|_| bytes)
        });
        let err = thread::spawn(move || {
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut stderr, &mut bytes).map(|_| bytes)
        });
        let deadline = Instant::now() + Duration::from_secs(60);
        let status = loop {
            if let Some(status) = self.ended() {
                break status;
            }
            assert!(Instant::now() < deadline, "the resolver did not end");
            thread::sleep(Duration::from_millis(5));
        };
        Output {
            status,
            stdout: out.join().unwrap().unwrap(),
            stderr: err.join().unwrap().unwrap(),
        }
    }
}

impl Drop for Stopped {
    fn drop(&mut self) {
        if !self.reaped {
            // SAFETY: the child is not reaped yet, so its process ID is still
            // its own. KILL also ends a stopped process.
            unsafe { libc::kill(self.pid(), libc::SIGKILL) };
            let _ = self.child.wait();
        }
    }
}
