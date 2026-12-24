// SPDX-License-Identifier: MIT
use crate::ez_str::{ez_memcmp, ez_strchr, ez_strlen};
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{
    ffi::{c_char, c_void},
    ptr::null_mut,
};
use STRQERESULTS::*;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let mut haystack: *const u8 = haystack.cast();
    let needle: *const u8 = needle.cast();
    // handle haystack equal needle & empty needle
    if haystack == needle || unsafe { needle.read() } == b'\0' {
        return haystack.cast_mut().cast();
    }

    haystack = unsafe {
        ez_strchr(haystack.cast(), needle.read() as c_char)
            .cast_const()
            .cast()
    };
    if haystack.is_null() {
        return null_mut();
    }

    unsafe {
        // handle short needle
        if needle.add(1).read() == b'\0' {
            return haystack.cast_mut().cast();
        } else if needle.add(2).read() == b'\0' {
            return strstr2_c(haystack.cast(), needle.cast());
        } else if needle.add(3).read() == b'\0' {
            return strstr3_c(haystack.cast(), needle.cast());
        }
    }

    unsafe {
        let (ms, p, needle_len) = find_ms_and_p(needle);
        let needle_right_len = needle_len - (ms.addr() - needle.addr());
        let needle_left_len = needle_len - needle_right_len;

        // Decide move distance
        let mut already_cmp = 0;
        let move_dist = if needle_left_len > needle_right_len {
            needle_left_len
        } else if ez_memcmp(needle.cast(), ms.cast(), needle_left_len) == 0 {
            already_cmp = needle_len - p;
            p
        } else {
            needle_right_len
        } + if already_cmp == 0 { 1 } else { 0 };

        // Start search
        let mut result = true; // true = EQ, false = NE
        loop {
            match streq(
                if result {
                    haystack
                } else {
                    haystack.add(already_cmp)
                },
                if result { ms } else { ms.add(already_cmp) },
            ) {
                EQ => {
                    let left_haystack: *const c_void = haystack.sub(needle_left_len).cast();
                    if ez_memcmp(left_haystack, needle.cast(), needle_left_len) == 0 {
                        return left_haystack.cast_mut().cast();
                    } else {
                        result = true;
                        haystack = haystack.add(move_dist);
                    }
                }
                NE(i) => {
                    result = false;
                    haystack = haystack.add(i + 1)
                }
                HAYSTACKEND => return null_mut(),
            }
        }
    }
}

#[inline]
fn strstr2_c(mut haystack: *const u8, needle: *const u8) -> *mut c_char {
    unsafe {
        let nl: u16 = (needle.read() as u16) << 8 | needle.add(1).read() as u16;
        let mut hs: u16 = (haystack.read() as u16) << 8 | haystack.add(1).read() as u16;
        haystack = haystack.add(2);
        while hs != nl {
            let c = haystack.read();
            if c == b'\0' {
                return null_mut();
            }
            hs = hs << 8 | c as u16;
            haystack = haystack.add(1);
        }
        haystack.sub(2).cast_mut().cast()
    }
}

#[inline]
fn strstr3_c(mut haystack: *const u8, needle: *const u8) -> *mut c_char {
    unsafe {
        let nl: u32 = (needle.read() as u32) << 16
            | (needle.add(1).read() as u32) << 8
            | needle.add(2).read() as u32;
        let mut hs: u32 = (haystack.read() as u32) << 16
            | (haystack.add(1).read() as u32) << 8
            | haystack.add(2).read() as u32;
        haystack = haystack.add(3);
        while hs != nl {
            let c = haystack.read();
            if c == b'\0' {
                return null_mut();
            }
            hs = (hs << 8 | c as u32) & 0xff_ff_ff;
            haystack = haystack.add(1);
        }
        haystack.sub(3).cast_mut().cast()
    }
}

fn find_ms_and_p(needle: *const u8) -> (*const u8, usize, usize) {
    // (ms, p, needle_len)
    let mut result = [(1usize, 1usize, unsafe { ez_strlen(needle.cast()) }); 2];
    for lo in 0..2 {
        // 0 = lo, 1 = rlo
        let (ms, p, needle_len) = &mut result[lo];
        let mut j = 1;
        let mut k = 0;
        while j + k < *needle_len {
            let c = unsafe { (needle.add(j + k).read(), needle.add(*ms + k).read()) };
            if if lo == 0 { c.0 < c.1 } else { c.0 > c.1 } {
                j += k + 1;
                k = 0;
                *p = j - *ms - 1;
            } else if c.0 == c.1 {
                if k != *p {
                    k += 1;
                } else {
                    j += *p + 1;
                    k = 0;
                }
            } else {
                *ms = j;
                j += 1;
                k = 0;
                *p = 0;
            }
        }
        *p += 1;
    }
    let result = result[if result[0].0 <= result[1].0 { 1 } else { 0 }];
    (unsafe { needle.add(result.0) }, result.1, result.2)
}

enum STRQERESULTS {
    EQ,
    NE(usize),
    HAYSTACKEND,
}
fn streq(haystack: *const u8, needle: *const u8) -> STRQERESULTS {
    unsafe {
        let mut haystack: *const u8 = haystack.cast();
        let mut needle: *const u8 = needle.cast();
        let mut count = 0;
        loop {
            let n = needle.read();
            let h = haystack.read();
            if n == b'\0' {
                return EQ;
            }
            if h == b'\0' {
                return HAYSTACKEND;
            }
            if n != h {
                return NE(count);
            }
            haystack = haystack.add(1);
            needle = needle.add(1);
            count += 1;
        }
    }
}
