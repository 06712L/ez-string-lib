use std::ffi::c_int;
use ez_string_lib::ez_str::ez_isupper;
use ::libc::isupper;

#[test]
fn char_whether_is_upper() {
    for c in 0..=u8::MAX {
        unsafe {assert_eq!(isupper(c as c_int) >= 1, ez_isupper(c.cast_signed()), "c: {c}")};
    }
}
