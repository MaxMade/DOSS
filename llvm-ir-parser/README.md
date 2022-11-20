# LLVM IR JIT

TODO.

## Workflow

The *LLVM IR JIT* relies heavily on `cargo` as being the default package manager for Rust.
`cargo` will cover almost every aspect of the development workflow.
Therefore, the following should serve as a short introduction.

### Building the Project

To comfortably build the *LLVM IR JIT* project, the `cargo build` subcommand may be invoked.
This may automatically create a new directory `target` in the project root.
By default, `cargo` will compile the local package and all of its dependencies as a debug build.
The final binary will be located at `target/debug/llvm-ir-jit`.
For an optimized build, the `--release` flag may be passed.

```sh
# Debug build
cargo build
# Release build
cargo build --release
```

### Running `llvm-ir-jit`

TODO.

```sh
cargo run -- -v --dump-ir tests_inputs/main_return_argc/test.bc
```

### Running the Tests

TODO.

```sh
# Running test suite
cargo test
# Running tests embedded in documentation
cargo test --doc
```

### Building the Documentation

TODO.

```sh
cargo doc
```

```sh
cargo doc --open
```

### Debugging

TODO.

```sh
rust-gdb target/debug/llvm-ir-jit
```

## Resources

* [LLVM Bitcode File Format](https://www.llvm.org/docs/BitCodeFormat.html)
* [LLVM Language Reference Manual](https://llvm.org/docs/LangRef.html)
* [LLVM: include/llvm/Bitcode/LLVMBitCodes.h Source File](https://llvm.org/doxygen/LLVMBitCodes_8h_source.html)
* [GitHub - llvm/llvm-project](https://github.com/llvm/llvm-project)
