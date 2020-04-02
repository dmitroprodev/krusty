//! String marshalling between Kotlin (UTF-16 via
//! jstring) and Rust (UTF-8).
//!
//! Rules (stable since v0.1.0):
//! * Rust owns the bytes; Kotlin gets a copy.
//! * `krusty_str_new` allocates, `krusty_str_free`
//!   releases. No pinning, no lifetimes across FFI.
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

/// Allocate a Rust string from UTF-8 bytes.
/// Returns a pointer; caller must call `free_str`.
pub fn str_from_utf8(bytes: &[u8]) -> *mut c_char {
    match CString::new(bytes) {
        Ok(cs) => {
            // leak intentionally; freed by free_str
            let s = cs.into_raw();
            s
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// Copy a Rust string out to a fresh Rust allocation.
pub fn str_take(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let c = unsafe { CStr::from_ptr(ptr) };
    c.to_str().ok().map(|s| s.to_string())
}

/// Free a string allocated by `str_from_utf8`.
pub fn free_str(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

/// Vector of bytes in, vector of bytes out — the
/// workhorse for image data (no string semantics).
pub fn bytes_to_vec(ptr: *const c_void, len: usize)
    -> Vec<u8> {
    if ptr.is_null() {
        return Vec::new();
    }
    let slice =
        unsafe { std::slice::from_raw_parts(ptr, len) };
    slice.to_vec()
}

/// Leak a Vec<u8> for the FFI boundary.
pub fn vec_to_raw(v: Vec<u8>)
    -> (*mut u8, usize) {
    let mut v = v;
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    (p, v.len())
}

pub fn free_bytes(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    // 2020: we do not keep the length, so this is
    // only used by the generator-emitted free path
    // which knows the size.
    let _ = unsafe { Vec::from_raw_parts(ptr, 0) };
}
