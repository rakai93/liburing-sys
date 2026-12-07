use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    std::fs::create_dir_all(&dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn main() {
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    let lib_copy = out_path.join("lib");
    if lib_copy.exists() {
        std::fs::remove_dir_all(&lib_copy).expect("failed to remove lib/ copy");
    }
    copy_dir_all("lib", &lib_copy).expect("failed to copy lib/");

    let lib_copy_src = lib_copy.join("src");

    Command::new("sh")
        .arg("configure")
        .current_dir(&lib_copy)
        .status()
        .expect("failed to configure liburing");
    Command::new("make")
        .arg("liburing-ffi.a")
        .current_dir(&lib_copy_src)
        .env("CFLAGS", "-fPIC -O2 -fno-plt")
        .status()
        .expect("failed to build liburing-ffi.a");

    println!("cargo:rustc-link-lib=static=uring-ffi");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rustc-link-search=native={}", lib_copy_src.display());

    let lib_copy_src_include = lib_copy_src.join("include");

    let bindings = bindgen::Builder::default()
        .allowlist_function("__io_uring.*")
        .allowlist_function("io_uring.*")
        .allowlist_var("IORING.*")
        .allowlist_var("IOSQE.*")
        .allowlist_type("io_uring.*")
        .header("wrapper.h")
        .clang_arg(format!("-I{}", lib_copy_src_include.display()))
        .generate()
        .expect("failed to generate bindings");

    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("failed to write bindings");
}
