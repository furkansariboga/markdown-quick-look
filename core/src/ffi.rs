//! The C interface; the only unsafe code of this crate.

use crate::{images, outline, render, Page, Place};
use std::ffi::{c_char, CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

unsafe fn path(text: *const c_char) -> PathBuf {
    if text.is_null() { PathBuf::new() } else { PathBuf::from(OsStr::from_bytes(CStr::from_ptr(text).to_bytes())) }
}

unsafe fn slice<'a>(bytes: *const u8, length: usize) -> &'a [u8] {
    if bytes.is_null() || length == 0 { &[] } else { std::slice::from_raw_parts(bytes, length) }
}

unsafe fn give(bytes: Vec<u8>, length: *mut usize) -> *mut u8 {
    *length = bytes.len();
    Box::into_raw(bytes.into_boxed_slice()) as *mut u8
}

/// # Safety
/// `bytes` has `length` bytes; the texts are null or C strings.
#[no_mangle]
pub unsafe extern "C" fn mdq_render(bytes: *const u8, length: usize, file: *const c_char, home: *const c_char) -> *mut Page {
    let folder = path(file).parent().map(Path::to_path_buf).unwrap_or_default();
    let place = Place { folder, home: path(home) };
    let bytes = slice(bytes, length);
    catch_unwind(AssertUnwindSafe(|| Box::into_raw(Box::new(render(bytes, place))))).unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// `page` is from `mdq_render`, and `length` can be written to.
#[no_mangle]
pub unsafe extern "C" fn mdq_html(page: *const Page, length: *mut usize) -> *const u8 {
    let page = &*page;
    *length = page.html.len();
    page.html.as_ptr()
}

/// # Safety
/// As above; `kind` has room for 32 bytes.
#[no_mangle]
pub unsafe extern "C" fn mdq_image(page: *const Page, index: usize, length: *mut usize, kind: *mut c_char) -> *mut u8 {
    let page = &*page;
    let Some((source, alt)) = page.references.images.get(index) else { return std::ptr::null_mut() };
    let found = catch_unwind(AssertUnwindSafe(|| page.place.load(source))).ok().flatten();
    let (content, name) = found.unwrap_or_else(|| (images::placeholder(alt), "image/svg+xml"));
    std::ptr::copy_nonoverlapping(name.as_ptr(), kind.cast(), name.len());
    *kind.add(name.len()) = 0;
    give(content, length)
}

/// # Safety
/// As above.
#[no_mangle]
pub unsafe extern "C" fn mdq_link(page: *const Page, index: usize, length: *mut usize) -> *const u8 {
    let page = &*page;
    match page.references.links.get(index) {
        Some(link) => {
            *length = link.len();
            link.as_ptr()
        }
        None => std::ptr::null(),
    }
}

/// # Safety
/// `page` is from `mdq_render` and is not used again.
#[no_mangle]
pub unsafe extern "C" fn mdq_close(page: *mut Page) {
    if !page.is_null() {
        drop(Box::from_raw(page));
    }
}

/// # Safety
/// `bytes` has `length` bytes, and `out_length` can be written to.
#[no_mangle]
pub unsafe extern "C" fn mdq_outline(bytes: *const u8, length: usize, out_length: *mut usize) -> *mut u8 {
    let bytes = slice(bytes, length);
    let text = catch_unwind(AssertUnwindSafe(|| outline(bytes))).unwrap_or_default();
    give(text.into_bytes(), out_length)
}

/// # Safety
/// Both are from `mdq_image` or `mdq_outline`.
#[no_mangle]
pub unsafe extern "C" fn mdq_free(bytes: *mut u8, length: usize) {
    if !bytes.is_null() {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes, length)));
    }
}
