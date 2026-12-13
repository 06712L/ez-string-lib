use ::std::{ptr::null_mut, ffi::c_char};
use ::errno::{set_errno, Errno};
use ::libc::EINVAL;
use crate::include::ez_strlen;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strncpy(target: *mut c_char, str_: *const c_char, n: usize) -> *mut c_char {
    if target.is_null() || str_.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    if n == 0 || target as *const c_char == str_ {
        return target;
    }
    let n = {
        let str_len = unsafe { ez_strlen(str_) };        
        if str_len < n  {
            str_len
        }
        else {
            n
        }
    };
    {
        unsafe {
            let mut target: *mut u8 = target.cast();
            let mut str_: *const u8 = str_.cast();
            for _ in 0..n {
                target.write(str_.read());
                target = target.add(1);
                str_ = str_.add(1);
            }
            target.write(b'\0');
        }
    }
    target
}
