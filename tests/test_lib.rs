// SPDX-License-Identifier: MIT
use std::ffi::CStr;
#[allow(nonstandard_style)]
pub const test_str: [&CStr; 31] = [
    c"aab",
    c"ababc",
    c"aaaaaaaaaaaabc",
    c"哎哎哎哎哎哎哎哎喲",
    c"Goo Goo Bird Tool",
    c"meow meow",
    c"meow meow meow",
    c"OH MY LINUX!",
    c"idiot-tic-tac-toe",
    c"int main(int argc, char *argv[]);",
    c"+-*/=",
    c"snake_case",
    c"哎喲！",
    c"海水倒灌了！",
    c"0123456789.",
    c"test\rtest\n",
    c"67%",
    c"Rite of Roll Wood",
    c"2^3=?",
    c"test@test.test",
    c"~/Downloads/test.mp4",
    c"long long long long long long long long long long long long long long",
    c"long long long long long long long long",
    c"",
    c"啊喔喔，看看這人還在嘗試破壞這個遊戲",
    c"OH NO NO NO",
    c"I can't fix you",
    c"676767676767676767676767676767676767676767676767676767676767676767676767676767676767676767676767676767676767676767",
    c"ow",
    c"喔喔",
    c"4",
];

#[macro_export]
macro_rules! max {
    ($a: expr, $b: expr) => {{
        let a = $a;
        let b = $b;
        if (a) > (b) { a } else { b }
    }};
}

#[macro_export]
macro_rules! min {
    ($a: expr, $b: expr) => {{
        let a = $a;
        let b = $b;
        if (a) < (b) { a } else { b }
    }};
}

#[macro_export]
macro_rules! sign {
    ($x: expr) => {
        {
            let x = $x;
            if x > 0 {
                1
            } else if x < 0 {
                -1
            } else {
                0
            }
        }
    };
}

#[macro_export]
macro_rules! test_errno {
    ($fn_name: ident, $function: expr, $retval: expr, $errno: expr) => {
        #[test]
        fn $fn_name() {
            use errno::{Errno, errno, set_errno};
            set_errno(errno::Errno(0));
            assert_eq!(unsafe { $function }, $retval);
            assert_eq!(errno(), Errno($errno));
        }
    };
    ($fn_name: ident, $function: expr, $retval: expr, $($test_msg: tt)+, $errno: expr, $($errno_msg: tt)+) => {
        #[test]
        fn $fn_name() {
            use errno::{Errno, errno, set_errno};
            set_errno(errno::Errno(0));
            assert_eq!(unsafe { $function }, $retval, $test_msg);
            assert_eq!(errno(), Errno($errno), $errno_msg);
        }
    };
}
