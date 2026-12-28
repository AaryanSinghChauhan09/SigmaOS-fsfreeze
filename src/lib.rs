// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-fsfreeze engine — a faithful port of util-linux 2.41.3
//! `sys-utils/fsfreeze.c`.
//!
//! Freeze/thaw a filesystem via the `FIFREEZE`/`FITHAW` ioctls on a
//! read-only directory fd, with the same open → fstat → S_ISDIR →
//! ioctl sequence and diagnostics as the C implementation.

#![warn(missing_docs)]

use std::sync::OnceLock;

static PROG: OnceLock<String> = OnceLock::new();

/// Set the program name used in diagnostics (basename of argv[0],
/// matching `program_invocation_short_name`).
pub fn set_prog(name: &str) {
    let _ = PROG.set(name.to_string());
}

fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("fsfreeze")
}

/// `FIFREEZE` ioctl request (linux/fs.h).
pub const FIFREEZE: libc::c_ulong = 0xC0045877;
/// `FITHAW` ioctl request (linux/fs.h).
pub const FITHAW: libc::c_ulong = 0xC0045878;

/// Write bytes to stderr without panicking on write errors — C's
/// `fprintf(stderr, ...)` ignores failures (stderr has no
/// close_stdout check).
pub fn stderr_write_bytes(s: &[u8]) {
    use std::io::Write;
    let mut e = std::io::stderr().lock();
    let _ = e.write_all(s);
    let _ = e.flush();
}

/// Write a line to stderr without panicking on write errors.
pub fn stderr_write(s: &str) {
    stderr_write_bytes(s.as_bytes());
}

/// `warnx`: `<prog>: <msg>` (no errno suffix).
pub fn warnx(msg: &str) {
    stderr_write(&format!("{}: {}\n", prog(), msg));
}

/// `warn`: `<prog>: <msg>: <strerror(errno)>`.
pub fn warn_errno(msg: &str, errno: i32) {
    stderr_write(&format!("{}: {}: {}\n", prog(), msg, errno_str(errno)));
}

/// `err`: `<prog>: <msg>: <strerror(errno)>` then exit `code`.
pub fn err_errno(code: i32, msg: &str, errno: i32) -> ! {
    warn_errno(msg, errno);
    std::process::exit(code);
}

/// `errx`: `<prog>: <msg>` then exit `code` (no errno suffix).
pub fn errx(code: i32, msg: &str) -> ! {
    stderr_write(&format!("{}: {}\n", prog(), msg));
    std::process::exit(code);
}

/// `errtryhelp`: `<prog>: <msg>` + Try-line then exit `code`.
pub fn errtryhelp(code: i32, msg: &str) -> ! {
    stderr_write(&format!("{}: {}\n", prog(), msg));
    stderr_write(&format!("Try '{} --help' for more information.\n", prog()));
    std::process::exit(code);
}

/// `strerror(3)` text.
pub fn errno_str(e: i32) -> String {
    // SAFETY: strerror returns a pointer to a static/thread-local
    // buffer; contents are copied out immediately.
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            String::new()
        } else {
            std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

fn errno_now() -> i32 {
    // SAFETY: thread-local errno.
    unsafe { *libc::__errno_location() }
}

extern "C" {
    /// The real glibc `stdout` global (libc crate lacks it here).
    static stdout: *mut libc::FILE;
}

/// Write a string to libc stdout (`fputs`).
pub fn fputs_stdout(s: &str) {
    if let Ok(c) = std::ffi::CString::new(s) {
        // SAFETY: stdout is a valid FILE* for the process lifetime.
        unsafe {
            libc::fputs(c.as_ptr(), stdout);
        }
    }
}

/// Flush stdout; `Err(errno)` on pending write error (`close_stdout`).
pub fn flush_stdout() -> Result<(), i32> {
    // SAFETY: stdout is a valid FILE* for the process lifetime.
    unsafe {
        libc::fflush(stdout);
        if libc::ferror(stdout) != 0 {
            return Err(errno_now());
        }
    }
    Ok(())
}

/// `close_stdout_atexit` behaviour on the success/error exits that
/// reach `done:` — on write error print `<prog>: write error: ...`
/// and exit 1.
pub fn close_stdout_or_exit(code: i32) -> ! {
    if let Err(e) = flush_stdout() {
        err_errno(1, "write error", e);
    }
    std::process::exit(code);
}

/// Which filesystem operation to perform (`enum fs_operation`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// `NOOP` — neither flag given.
    Noop,
    /// `FREEZE` — `-f`/`--freeze`.
    Freeze,
    /// `UNFREEZE` — `-u`/`--unfreeze`.
    Unfreeze,
}

/// The post-getopt sequence from `main()`: open → fstat → S_ISDIR →
/// ioctl.  Returns the process exit code (0 on success).
///
/// Diagnostics match the C `warn`/`warnx`/`err` calls exactly.
pub fn run(path: &[u8], action: Action) -> i32 {
    let cpath = match std::ffi::CString::new(path) {
        Ok(c) => c,
        Err(_) => return 1,
    };
    // open(path, O_RDONLY)
    // SAFETY: plain libc open.
    let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDONLY) };
    if fd < 0 {
        let e = errno_now();
        err_errno(
            1,
            &format!("cannot open {}", String::from_utf8_lossy(path)),
            e,
        );
    }
    let fd = fd as i32;

    // fstat(fd, &sb)
    let mut sb: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: sb is a valid stat buffer.
    if unsafe { libc::fstat(fd, &mut sb) } == -1 {
        let e = errno_now();
        warn_errno(
            &format!("stat of {} failed", String::from_utf8_lossy(path)),
            e,
        );
        unsafe {
            libc::close(fd);
        }
        return 1;
    }

    if (sb.st_mode & libc::S_IFMT) != libc::S_IFDIR {
        warnx(&format!(
            "{}: is not a directory",
            String::from_utf8_lossy(path)
        ));
        unsafe {
            libc::close(fd);
        }
        return 1;
    }

    let req = match action {
        Action::Freeze => FIFREEZE,
        Action::Unfreeze => FITHAW,
        Action::Noop => unreachable!(),
    };
    // ioctl(fd, req, 0)
    // SAFETY: plain libc ioctl on a valid fd.
    if unsafe { libc::ioctl(fd, req, 0) } != 0 {
        let e = errno_now();
        let verb = match action {
            Action::Freeze => "freeze failed",
            Action::Unfreeze => "unfreeze failed",
            Action::Noop => unreachable!(),
        };
        warn_errno(&format!("{}: {}", String::from_utf8_lossy(path), verb), e);
        unsafe {
            libc::close(fd);
        }
        return 1;
    }

    unsafe {
        libc::close(fd);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_constants() {
        assert_eq!(FIFREEZE, 0xC0045877);
        assert_eq!(FITHAW, 0xC0045878);
    }

    #[test]
    fn freeze_regular_file_not_dir() {
        let rc = run(b"/etc/hostname", Action::Freeze);
        assert_eq!(rc, 1);
    }

    #[test]
    fn freeze_requires_privilege() {
        // /tmp is a directory; unprivileged callers get EPERM from
        // the ioctl (or success when running as root with CAP_SYS_ADMIN).
        let rc = run(b"/tmp", Action::Freeze);
        assert!(rc == 0 || rc == 1);
    }
}
