fn main() {
    napi_build::setup();

    // The Pirate core is built separately by `scripts/build-native-host.ts`,
    // which sets this to the directory holding libpirate_ffi_native.a. That
    // directory also holds the core's dylib, which the linker prefers to an
    // archive of the same name, leaving the addon loading the core from this
    // machine's build tree. Naming the archive by path links it statically.
    if let Ok(dir) = std::env::var("PIRATE_FFI_LIB_DIR") {
        let archive = std::path::Path::new(&dir).join("libpirate_ffi_native.a");
        println!("cargo:rustc-link-arg-cdylib={}", archive.display());
        println!("cargo:rerun-if-changed={}", archive.display());
    }
    println!("cargo:rerun-if-env-changed=PIRATE_FFI_LIB_DIR");
}
