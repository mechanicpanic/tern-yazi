//! The helper mode the Yazi plugin runs through the bridge's `helper` path.

use std::ffi::OsString;
use std::io;

use crate::sys::{cstr, invalid, last_error};

// The Lua filesystem API only exposes overwriting rename. Keep collision
// refusal atomic at the process boundary instead of stat+rename.
pub(crate) fn rename_no_replace(args: &[OsString]) -> io::Result<i32> {
    if args.len() != 2 {
        return Err(invalid("rename requires source and destination"));
    }
    let source = cstr(&args[0])?;
    let target = cstr(&args[1])?;
    if unsafe { rename_exclusive(source.as_ptr(), target.as_ptr()) } != 0 {
        return Err(last_error());
    }
    Ok(0)
}

#[cfg(target_os = "linux")]
unsafe fn rename_exclusive(
    source: *const libc::c_char,
    target: *const libc::c_char,
) -> libc::c_int {
    libc::renameat2(
        libc::AT_FDCWD,
        source,
        libc::AT_FDCWD,
        target,
        libc::RENAME_NOREPLACE,
    )
}

#[cfg(target_os = "macos")]
unsafe fn rename_exclusive(
    source: *const libc::c_char,
    target: *const libc::c_char,
) -> libc::c_int {
    libc::renamex_np(source, target, libc::RENAME_EXCL)
}
