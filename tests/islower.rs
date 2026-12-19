use std::ffi::c_int;
use ez_string_lib::ez_str::ez_islower;
use ::libc::islower;

#[test]
fn char_is_lower() {
    for c in b'a'..=b'z' {
        unsafe {assert_eq!(islower(c as c_int) >= 1, ez_islower(c.cast_signed()), "c: {c}")};
    }
}

#[test]
fn char_is_not_lower() {
    for c in 0u8..u8::MAX {
        if unsafe {islower(c as c_int)} < 1 { 
            unsafe {assert_eq!(islower(c as c_int) >= 1, ez_islower(c.cast_signed()), "c: {c}")};
        }
        else {
            continue;
        }
    }
}
