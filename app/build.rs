fn main() {
    println!("cargo:rerun-if-env-changed=PIM_LIB_DIR");
    if std::env::var_os("CARGO_FEATURE_HW").is_some() {
        let dir = std::env::var("PIM_LIB_DIR").expect("set PIM_LIB_DIR for the hw feature");
        println!("cargo:rustc-link-search=native={dir}");
        let shim = "src/hw/shim.cc";
        println!("cargo:rerun-if-changed={shim}");
        cc::Build::new()
            .cpp(true)
            .cpp_link_stdlib(None)
            .file(shim)
            .include(format!("{dir}/include"))
            .compile("pimshim");
        println!("cargo:rustc-link-lib=static:-bundle=rgbmatrix");
        println!("cargo:rustc-link-lib=static:-bundle=ws2811");
        // Not bundled into the rlib: libstdc++.a is found by the cross linker.
        println!("cargo:rustc-link-lib=static:-bundle=stdc++");
    }
}
