use ::std::fs;

fn main() {
    let bindgen = bindgen::Builder::default()
        .header("include/ez-string.h")
        .ctypes_prefix("::std::ffi")
        .generate()
        .expect("Unable to generate bindings");
    let mut output = String::from("// SPDX-License-Identifier: MIT\n");
    output.push_str(&bindgen.to_string());

    fs::write("src/include.rs", output)
        .expect("Failed to write bindings");
}
