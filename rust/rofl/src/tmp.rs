//! A process's temporary files, in a directory of its own, `$TMPDIR/rofl-PID/`: a process killed, or one that ends by
//! `exit` with something still held, drops nothing, and the next `rofl` sweeps the directory of a process no longer
//! running (`sweep`).

use std::path::PathBuf;

/// `name` in this process's temporary directory, made where it is not yet.
pub fn at(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rofl-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&d);
    d.join(name)
}

/// The directories of processes no longer running taken away, whatever they left in them.
pub fn sweep() {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.strip_prefix("rofl-").and_then(|p| p.parse::<u32>().ok()) else { continue };
        if pid != std::process::id() && !alive(pid) && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// A kept world read in place is held while `f` is open: what frees the disk leaves it (`unheld`).
pub fn hold(f: &std::fs::File) {
    #[cfg(unix)]
    // SAFETY: a descriptor of an open file
    unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(f), libc::LOCK_SH | libc::LOCK_NB) };
    #[cfg(not(unix))]
    let _ = f;
}

/// Whether no process, this one too, holds the file at `p` (`hold`); no where that cannot be told.
#[cfg(unix)]
pub fn unheld(p: &std::path::Path) -> bool {
    // SAFETY: a descriptor of an open file
    std::fs::File::open(p).is_ok_and(|f| unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&f), libc::LOCK_EX | libc::LOCK_NB) } == 0)
}

/// This process's directory taken away where nothing is left in it.
pub fn leave() {
    let _ = std::fs::remove_dir(std::env::temp_dir().join(format!("rofl-{}", std::process::id())));
}

/// Is the process `pid` alive (a writer whose temp file is not to be taken from under it)?
#[cfg(unix)]
pub fn alive(pid: u32) -> bool {
    // SAFETY: signal 0 only asks whether the process exists
    let r = unsafe { libc::kill(pid as libc::pid_t, 0) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(windows)]
pub fn alive(pid: u32) -> bool {
    const QUERY: u32 = 0x1000; // PROCESS_QUERY_LIMITED_INFORMATION
    const STILL_ACTIVE: u32 = 259;
    const ACCESS_DENIED: i32 = 5;
    // SAFETY: a handle opened here is closed here; the exit code is a u32 the call fills
    unsafe {
        let h = win::OpenProcess(QUERY, 0, pid);
        if h.is_null() {
            // a process that exists and is not ours to ask is alive; one that does not exist is not
            return std::io::Error::last_os_error().raw_os_error() == Some(ACCESS_DENIED);
        }
        let mut code = 0u32;
        let ok = win::GetExitCodeProcess(h, &mut code) != 0;
        win::CloseHandle(h);
        !ok || code == STILL_ACTIVE
    }
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        pub fn GetExitCodeProcess(h: *mut c_void, code: *mut u32) -> i32;
        pub fn CloseHandle(h: *mut c_void) -> i32;
    }
}

#[cfg(not(any(unix, windows)))]
pub fn alive(_: u32) -> bool {
    true
}
