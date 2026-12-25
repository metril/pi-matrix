use std::fmt::Write;

/// Lists `assets/thumbs/*.png` as `THUMBS`, so a new style needs no code.
fn thumbs() {
    let dir =
        std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/thumbs");
    println!("cargo:rerun-if-changed=assets/thumbs");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("assets/thumbs")
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".png").map(String::from))
        .collect();
    names.sort();
    let mut out = String::from("const THUMBS: &[(&str, &[u8])] = &[\n");
    for n in names {
        let path = dir.join(format!("{n}.png"));
        writeln!(out, "    ({n:?}, include_bytes!({path:?})),").unwrap();
    }
    out.push_str("];\n");
    let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("thumbs.rs");
    std::fs::write(to, out).unwrap();
}

fn main() {
    thumbs();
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
