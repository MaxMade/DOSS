# LLVM IR Parser

A parser targeting LLVM IR with minimal dependencies written in Rust.

The *LLVM IR Parser* reads an LLVM bitcode module and turns it into an addressable
in-memory representation without linking against the LLVM project itself.
The crate is `#![no_std]` and needs nothing beyond `alloc`, so it also runs in
freestanding environments such as an operating-system kernel; the command-line binary
is an optional convenience behind the `bin` feature.

Reading a module proceeds in three stages.
`src/parser/` walks the bit stream and decodes the abbreviations, blocks and records
that make up the bitcode container.
`src/internal_bitcode/` assembles those records into provisional entities whose
operands are still numeric references.
`src/resolve/` finally rewrites the references into direct links and yields the public
representation in `src/bitcode/`: types, constants, global variables, functions, basic
blocks, instructions, metadata and inline assembly.

The decoded record layouts follow LLVM 15; modules emitted by later releases are read
as far as they stay within the records the decoder knows, which has been exercised up
to LLVM 18.1.6.

## Workflow

The *LLVM IR Parser* relies heavily on `cargo` as being the default package manager for Rust.
`cargo` will cover almost every aspect of the development workflow.
Therefore, the following should serve as a short introduction.

### Toolchain

The crate is `#![no_std]` and relies on unstable language and library features, so a
**nightly** toolchain is mandatory.
A stable compiler rejects the crate before any code is compiled.

```
error[E0554]: `#![feature]` may not be used on the stable release channel
 --> src/lib.rs:6:1
  |
6 | #![feature(lang_items)]
  | ^^^^^^^^^^^^^^^^^^^^^^^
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

To comfortably build the *LLVM IR Parser* project, the `cargo build` subcommand may be invoked.
This may automatically create a new directory `target` in the project root.
By default, `cargo` will compile the local package and all of its dependencies as a debug build.
The final binary will be located at `target/debug/llvm-ir-parser`.
For an optimized build, the `--release` flag may be passed.

```sh
# Debug build
cargo build
# Release build
cargo build --release
```

### Running `llvm-ir-parser`

There exist primarily two methods for executing the built binary:
Either the output file (e.g. `target/debug/llvm-ir-parser`) may be invoked directly, or the binary is started using `cargo run` as a convenient wrapper script.
The second approach has the major advantage that any change to the sources will automatically trigger a new build process.

```sh
cargo run -- -v --dump-ir tests_inputs/main_return_argc/test.bc
```

### Running the Tests

The *LLVM IR Parser* project uses automated tests to ensure functionality and code quality.
The test input files are located at `tests_inputs/` and structured according to the tested crate (or file).
Additionally, test cases may be directly embedded within the documentation comments to directly provide an example use case.
Those test cases are checked if the `--doc` flag is passed to `cargo test`.
For more details on testing in Rust, see the chapter [Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html) of *The Rust Programming Language* book and/or [Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html).

```sh
# Running the test suite
cargo test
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
rust-gdb target/debug/llvm-ir-parser
```

## Resources

* LLVM
	* [LLVM Bitcode File Format](https://www.llvm.org/docs/BitCodeFormat.html)
	* [LLVM Language Reference Manual](https://llvm.org/docs/LangRef.html)
	* [LLVM: include/llvm/Bitcode/LLVMBitCodes.h Source File](https://llvm.org/doxygen/LLVMBitCodes_8h_source.html)
	* [GitHub - llvm/llvm-project](https://github.com/llvm/llvm-project)
* Rust
	* [The Rust Programming Language](https://doc.rust-lang.org/stable/book/)
	* [The rustdoc book](https://doc.rust-lang.org/rustdoc/)
