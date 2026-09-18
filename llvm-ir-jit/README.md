# LLVM IR JIT

A jit targeting LLVM IR with minimal dependencies written in Rust.

The *LLVM IR JIT* compiles the functions of an LLVM bitcode module to x86_64 machine
code at runtime, using `llvm-ir-parser` as its front end and no part of the LLVM
project itself.
The crate is `#![no_std]` and can be built freestanding, so the compiler may live
inside the very operating system it compiles.

A function is never called directly.
Each one is bound to an entry of the global function pointer table in `src/jit/gfp.rs`,
which holds a trampoline alongside the current state of that function.
Calling a function that has not been compiled yet enters its trampoline, which invokes
the compiler and then forwards to the emitted code; afterwards the trampoline is a
plain jump.
Since an entry may be rewritten at any time, a function can also be recompiled while
the system runs.
Where compilation is not permissible at all, for instance in an interrupt handler, the
interpreter in `src/jit/interpreter/` executes the function instead and queues it for
later compilation.

Compilation itself is a pipeline of passes registered with the pass manager in
`src/passes/`, which resolves dependencies and invalidations on its own.
The analyses cover control-flow graphs, dominators, definition-use chains, loops and
lifetimes; the transformations cover lowering into the representation in `src/lowered/`,
simplification, dead-code elimination, register allocation by linear scan and code
generation through the assembler in `src/assembler/`.
Optimisations that specialise a function for the workload it currently serves are
added as ordinary passes, and two are included: `spectrev1_mitigation` inserts
speculation barriers, and the `static_call_*` passes replace indirect calls whose
targets profiling has shown to be stable.

Everything the surrounding system has to supply is declared in
`src/jit/callbacks.rs`.

## Workflow

The *LLVM IR JIT* relies heavily on `cargo` as being the default package manager for Rust.
`cargo` will cover almost every aspect of the development workflow.
Therefore, the following should serve as a short introduction.

### Toolchain

The crate is `#![no_std]` and relies on unstable language and library features, so a
**nightly** toolchain is mandatory.
At least `1.100.0-nightly` is required, as the sources use `Step::forward_overflowing`
and the `try_update` method of the atomic types.
A stable compiler rejects the crate before any code is compiled.

```
error[E0554]: `#![feature]` may not be used on the stable release channel
 --> src/lib.rs:5:1
  |
5 | #![feature(allocator_api)]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The `rust-toolchain.toml` next to this file pins the channel, and `rustup` honours it
for every `cargo` invocation made from this directory.
It is not consulted when `cargo` runs from a directory further up, such as a workspace
root, so the channel has to be named explicitly there.

```sh
rustup toolchain install nightly

# From this directory the pin applies
cargo build
# From anywhere else the channel has to be named
cargo +nightly build
```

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

There exist primarily two methods for executing the built binary:
Either the output file (e.g. `target/debug/llvm-ir-jit`) may be invoked directly, or the binary is started using `cargo run` as a convenient wrapper script.
The second approach has the major advantage that any change to the sources will automatically trigger a new build process.

```sh
cargo run -- -v test_inputs/main_return_argc/test.bc
```

### Running the Tests

The *LLVM IR JIT* project uses automated tests to ensure functionality and code quality.
The test input files are located at `test_inputs/` and structured according to the tested crate (or file).
Additionally, test cases may be directly embedded within the documentation comments to directly provide an example use case.
Those test cases are checked if the `--doc` flag is passed to `cargo test`.
For more details on testing in Rust, see the chapter [Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html) of *The Rust Programming Language* book and/or [Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html).

```sh
# Running the test suite
cargo nextest run # Use next-generation test runner for Rust projects
# Running tests embedded in the documentation
cargo test --doc
```

### Building the Documentation

As with nearly every modern programming language, Rust provides a standardized way of writing documentation in the form of specialized comment strings which are parsed by the `cargo doc` command.
For more details on writing documentation in Rust, see the chapter [How to write documentation](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html) of *The rustdoc book*.

**Note**: `cargo doc` will generate warnings for invalid input.
These issues should be immediately addressed!

```sh
cargo doc
```

The `--open` flag will open the docs in the default browser.

```sh
cargo doc --open
```

### Debugging

Most distributions will ship the `rust-gdb` wrapper script as part of their Rust package.
It enables language-specific extensions (e.g. types) for `gdb` by adding the required python scripts (typically located at `/lib/rustlib/etc/`) to its auto-load path.
To start the debugging session, the debug-build should be used.

**Caution**: Unlike `cargo`, `rust-gdb` will **not** recompile the package upon change.

```sh
rust-gdb target/debug/llvm-ir-jit
```

### LLVM

As of the time of writing, the latest supported LLVM version is **18.1.6**.
Future versions may potentially be supported but are currently untested.
To build `clang` from source, see the following guide:

```sh
git clone --branch "llvmorg-18.1.6" --depth 1 https://github.com/llvm/llvm-project.git
cd llvm-project
cmake -S llvm -B build -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release -DLLVM_ENABLE_PROJECTS="clang"
make -C build -j `nproc`
```

## Resources

* LLVM
	* [GitHub - llvm/llvm-project](https://github.com/llvm/llvm-project)
	* [LLVM Language Reference Manual](https://llvm.org/docs/LangRef.html)
	* [LLVM Bitcode File Format](https://www.llvm.org/docs/BitCodeFormat.html)
* Rust
	* [The Rust Programming Language](https://doc.rust-lang.org/stable/book/)
	* [The rustdoc book](https://doc.rust-lang.org/rustdoc/)
