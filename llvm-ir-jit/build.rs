fn main() {
    // Build test dependencies
    #[cfg(feature = "std")]
    println!("cargo::rerun-if-changed=src/tests/output.c");

    #[cfg(feature = "std")]
    cc::Build::new()
        .file("src/tests/output.c")
        .compile("output");
}
