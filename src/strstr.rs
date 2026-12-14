use ::errno::{Errno, set_errno};
use libc::EINVAL;
use ::std::{ffi::c_char, ptr::{null, null_mut}};


pub extern "C" fn ez_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let mut haystack: *const u8 = haystack.cast();
    let mut needle: *const u8 = needle.cast();
    if haystack == needle || unsafe { needle.read() } == b'\0' {
        return haystack.cast_mut().cast();
    }
    todo!("ez_strstr() is waiting for ez_strchr() to implement. ⏳");
}

fn streq(haystack: *const c_char, needle: *const c_char) -> bool {
    loop {
        unsafe {
            let mut haystack: *const u8 = haystack.cast();
            let mut needle: *const u8 = needle.cast();
            while haystack.read() == needle.read() {
                if needle.read() == b'\0' {
                    return true;
                }
                haystack = haystack.add(1);
                needle = needle.add(1);
            }
            return false;
        }
    }
}
