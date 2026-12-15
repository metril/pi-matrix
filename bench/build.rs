fn main() {
    println!("cargo:rerun-if-env-changed=BENCH_LIB_DIR");
    if std::env::var_os("CARGO_FEATURE_HW").is_some() {
        let dir = std::env::var("BENCH_LIB_DIR").expect("set BENCH_LIB_DIR for the hw feature");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rerun-if-changed=src/shim.cc");
        cc::Build::new()
            .cpp(true)
            .file("src/shim.cc")
            .include(format!("{dir}/include"))
            .compile("benchshim");
        println!("cargo:rustc-link-lib=static=rgbmatrix");
        println!("cargo:rustc-link-lib=static=ws2811");
        println!("cargo:rustc-link-lib=static=stdc++");
    }
}
