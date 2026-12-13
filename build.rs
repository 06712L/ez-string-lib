fn main() {
    let bindgen = bindgen::Builder::default()
        .header("include/ez-string.h")
        .ctypes_prefix("::std::ffi")
        .generate()
        .expect("Unable to generate bindings");

    bindgen
        .write_to_file("src/include.rs")
        .expect("Failed to write bindings");
}
