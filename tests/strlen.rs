// SPDX-License-Identifier: MIT
use errno::{errno, Errno};
use ez_string_lib::include::ez_strlen;
use libc::strlen;
mod test_lib;

#[test]
fn str_null() {
    assert_eq!(unsafe {ez_strlen(std::ptr::null())}, usize::MAX - 1);
    assert_eq!(errno(), Errno(libc::EINVAL));
}

#[test]
fn str_len() {
    for str_ in test_lib::test_str {
        let ez_test = unsafe { ez_strlen(str_.as_ptr() as *const i8) };
        assert_ne!(ez_test, usize::MAX - 1);
        let std_test = unsafe { strlen(str_.as_ptr()) };
        assert_eq!(ez_test, std_test);
    }
}
