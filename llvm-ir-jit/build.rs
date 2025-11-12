fn main() {
    // Build test dependencies
    #[cfg(feature = "std")]
    println!("cargo::rerun-if-changed=src/tests/output.c");

    #[cfg(feature = "std")]
    cc::Build::new()
        .file("src/tests/output.c")
        .compile("output");

    // Build assembly dependencies
    println!("cargo::rerun-if-changed=src/jit/optimize.S");
    cc::Build::new()
        .file("src/jit/optimize.S")
        .compile("optimize");

    println!("cargo::rerun-if-changed=src/debug/gdb.S");
    cc::Build::new().file("src/debug/gdb.S").compile("gdb");
}
