fn main() {
    println!("cargo:rerun-if-changed=assets/icon.res");
    let manifest = env!("CARGO_MANIFEST_DIR");
    let res = std::path::Path::new(manifest).join("assets").join("icon.res");
    let mut arg = res.to_string_lossy().into_owned();
    if arg.contains(' ') {
        arg = format!("\"{}\"", arg);
    }
    println!("cargo:rustc-link-arg-bins={}", arg);
}
