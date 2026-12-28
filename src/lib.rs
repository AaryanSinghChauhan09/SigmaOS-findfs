// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-findfs engine — a faithful port of util-linux 2.41.3
//! `misc-utils/findfs.c`.
//!
//! Upstream findfs is itself a thin wrapper over libblkid's
//! `blkid_evaluate_tag(3)`; this port calls the same library function
//! through `dlopen`/`dlsym` so tag evaluation (udev `/dev/disk/by-*`
//! links, blkid cache scan, superblock verification) stays identical.
//!
//! `unsafe` is used for the dlopen/dlsym FFI — no safe-std equivalent
//! exists.

use std::ffi::{CStr, CString};
use std::sync::OnceLock;

/// `blkid_evaluate_tag(token, NULL, NULL)` via dlopen'd libblkid.
///
/// Returns the resolved device path, or `None` when the tag cannot be
/// resolved (or libblkid is unavailable). The returned string is a
/// copy; the library allocation is freed before returning.
pub fn evaluate_tag(token: &[u8]) -> Option<String> {
    static ADDRS: OnceLock<Option<usize>> = OnceLock::new();
    let addr = ADDRS.get_or_init(|| unsafe {
        let lib = CString::new("libblkid.so.1").unwrap();
        let h = libc::dlopen(lib.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
        if h.is_null() {
            return None;
        }
        let a = libc::dlsym(h, c"blkid_evaluate_tag".as_ptr());
        if a.is_null() {
            return None;
        }
        Some(a as usize)
    });
    let addr = (*addr)?;
    type FnEval = unsafe extern "C" fn(
        *const libc::c_char,
        *const libc::c_char,
        *mut libc::c_void,
    ) -> *mut libc::c_char;
    let eval: FnEval = unsafe { std::mem::transmute(addr) };
    let ctoken = CString::new(token).ok()?;
    // SAFETY: blkid_evaluate_tag(token, NULL, NULL) returns a
    // malloc'd string or NULL; both args are valid C strings / NULL.
    let res = unsafe { eval(ctoken.as_ptr(), std::ptr::null(), std::ptr::null_mut()) };
    if res.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(res) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: `res` was allocated by libblkid via malloc.
    unsafe { libc::free(res as *mut libc::c_void) };
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_token_returned_verbatim() {
        // blkid_evaluate_tag with no '=' returns a copy of the token.
        assert_eq!(evaluate_tag(b"/dev/null").as_deref(), Some("/dev/null"));
        assert_eq!(evaluate_tag(b"8:1").as_deref(), Some("8:1"));
        assert_eq!(evaluate_tag(b"-").as_deref(), Some("-"));
        assert_eq!(evaluate_tag(b"--").as_deref(), Some("--"));
    }

    #[test]
    fn unresolvable_tag_is_none() {
        assert_eq!(evaluate_tag(b"LABEL=no-such-label-xyz").map(|_| ()), None);
        assert_eq!(evaluate_tag(b"UUID=no-such-uuid-xyz").map(|_| ()), None);
    }
}
