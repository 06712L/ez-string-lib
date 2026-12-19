use std::ffi::c_int;
use ez_string_lib::ez_str::ez_isupper;
use ::libc::isupper;

#[test]
fn char_is_upper() {
    for c in b'A'..=b'Z' {
        unsafe {assert_eq!(isupper(c as c_int) >= 1, ez_isupper(c.cast_signed()), "c: {c}")};
    }
}

#[test]
fn char_is_not_upper() {
    for c in 0u8..u8::MAX {
        if unsafe {isupper(c as c_int)} < 1 { 
            unsafe {assert_eq!(isupper(c as c_int) >= 1, ez_isupper(c.cast_signed()), "c: {c}")};
        }
        else {
            continue;
        }
    }
}
