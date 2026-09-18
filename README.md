# DOSS

A just-in-time compiler for entire operating systems, written in Rust.

Conventional operating systems are compiled ahead of time, which forces a single
static configuration to serve every deployment.
*DOSS* instead compiles the operating system on demand, so that the running kernel
may be specialised for the workload it currently serves and specialised again whenever
that workload changes.
Specialisations are expressed as ordinary compiler passes, which makes them reusable
across use cases rather than bespoke for each one.

The compiler operates on the intermediate representation of the LLVM project, but is
implemented in Rust and does not depend on the LLVM project itself.
This keeps the resource requirements low enough to run inside a kernel, where
allocation and preemption are restricted.

## Publication

*DOSS* is described in the following paper.

> Maximilian Ott, Phillip Raffeck, Volkmar Sieh, Wolfgang Schröder-Preikschat,
> Rüdiger Kapitza, Henriette Herzog, and Timo Hönig. 2026.
> DOSS: A Framework for Dynamic Operating-System Specialisation that came Just-in-Time.
> In *Proceedings of 27th ACM International Middleware Conference (MW ’26)*.

## Overview

An operating system that embeds *DOSS* is split into two parts.
The machine-specific part contains the bootstrapping and low-level platform code.
It offers little potential for specialisation and is therefore compiled ahead of time
into a static library, `arch.a`.
The system part contains the actual kernel logic and is compiled into a single
bitcode module, `sys.bc`, which is left to *DOSS* to compile at runtime.

Three components cooperate to make this work.

* The *Parser* reads a bitcode module and resolves it into an addressable form.
* The *Interpreter* executes functions in contexts where compilation is not
  permissible, such as interrupt handlers, and requests their compilation for later.
* The *JIT* compiles a function on demand and installs the emitted code.

Calls never reach a function directly.
Each function is bound to an entry in the global function pointer table, which holds
a small trampoline together with the current state of that function.
Calling a not-yet-compiled function branches into its trampoline, which saves the
calling context, invokes the compiler, and afterwards forwards to the emitted code.
Once a function has been compiled, the same trampoline becomes a plain jump to its
machine code, so the indirection costs one branch.
Because the entry may be updated at any time, a function may also be recompiled while
the system is running, which is what makes dynamic specialisation possible.

## Repository Layout

This repository is a Cargo workspace holding the two crates that make up the
compiler.
The operating systems that embed it are maintained separately.

```
llvm-ir-parser/          The bitcode parser
	src/parser/          Bit-level reader and bitcode reader
	src/bitcode/         The public representation of a module
	src/internal_bitcode/  Block and record decoding
	src/resolve/         Resolution of references within a module

llvm-ir-jit/             The interpreter and the just-in-time compiler
	src/jit/gfp.rs       Global function pointer table and trampolines
	src/jit/interpreter/ The interpreter
	src/jit/callbacks.rs The interface the operating system has to provide
	src/jit/allocator.rs Core-local bump allocators for constrained contexts
	src/passes/          Analyses and transformations
	src/lowered/         The lowered representation the backend consumes
	src/assembler/       Instruction encoding
	src/arch/            Architecture-specific support
```

Analyses and transformations are registered with a pass manager, which resolves their
dependencies and invalidations automatically.
The supplied analyses cover control-flow graphs, dominators, definition-use chains,
loop identification and lifetimes; the supplied transformations cover lowering,
simplification, dead-code elimination, register allocation by linear scan, and code
generation.
Specialisations are added the same way, and two of them are included:
`passes/transformations/spectrev1_mitigation.rs` inserts speculation barriers, and
`passes/analysis/static_call_llvm.rs` together with the `static_call_*` transformations
replaces indirect calls whose targets profiling has shown to be stable.

## Workflow

`cargo` covers almost every aspect of the development workflow and may be invoked from
the repository root, which is where the workspace manifest lives.

### Toolchain

Both members are `#![no_std]` crates that rely on unstable language and library
features, so a **nightly** toolchain is mandatory.
At least `1.100.0-nightly` is required, as the sources use `Step::forward_overflowing`
and the `try_update` method of the atomic types.

Each member pins the channel in its own `rust-toolchain.toml`, but `rustup` selects a
toolchain from the directory `cargo` is invoked in, and the workspace root carries no
such file.
Running `cargo` from the repository root therefore falls back to the default toolchain,
and a stable default fails before any code is compiled.

```
error[E0554]: `#![feature]` may not be used on the stable release channel
 --> llvm-ir-parser/src/lib.rs:6:1
  |
6 | #![feature(lang_items)]
  | ^^^^^^^^^^^^^^^^^^^^^^^
```

Either name the channel on every invocation, or set an override for the checkout once.

```sh
rustup toolchain install nightly

# Select nightly for a single invocation
cargo +nightly build --workspace
# ... or once for every later invocation made from this directory
rustup override set nightly
```

The remaining examples assume that nightly is in effect.

### Building the Project

Building the whole workspace compiles both members in dependency order.
The `[profile.dev]` and `[profile.release]` settings are declared once in the root
manifest, as `cargo` ignores profile sections in workspace members.

```sh
# Build every member
cargo build --workspace
# Build a single member
cargo build -p llvm-ir-parser
cargo build -p llvm-ir-jit
# Optimized build
cargo build --workspace --release
```

### Running the Tests

```sh
# Running the test suite
cargo nextest run --workspace
# Running tests embedded in the documentation
cargo test --workspace --doc
```

### Generating the Test Inputs

The test inputs are **not** stored in the repository; they are generated from the
`test.c` sources next to them and require `clang`.
Both members provide a `Makefile` that builds every artefact the test suite expects.

```sh
# Generate the inputs for both members
make -C llvm-ir-parser/tests_inputs
make -C llvm-ir-jit/test_inputs
# Remove the generated artefacts again
make -C llvm-ir-jit/test_inputs clean
```

### Building the Documentation

```sh
cargo doc --workspace --no-deps
# Open the docs in the default browser
cargo doc --workspace --no-deps --open
```

## Embedding DOSS in an Operating System

For a hosted build the compiler is an ordinary library.
For use inside a kernel it is built freestanding and linked as the static library
`libdoss.a`.

### What the Operating System Has to Provide

*DOSS* is not tied to a particular kernel.
It expects a small set of callbacks, declared in `llvm-ir-jit/src/jit/callbacks.rs`,
covering thread identity and creation, preemption masking, dynamic memory, and the
memory pools the compiler emits code into.
Reclamation of superseded code is epoch based, so the operating system is also asked
for the oldest epoch still in use.
Beyond the callbacks, the compiler assumes that kernel-level threads are not
arbitrarily preemptable and that the system part can be emitted as a bitcode module by
Clang.

### Building `libdoss.a`

The freestanding build produces the static library for the bare-metal target described
by `llvm-ir-jit/x86_64-freestanding.json`.
On the branches that support it, the crate is declared as `[lib] name = "doss"` with
`crate-type = ["lib", "staticlib"]`, and its default feature is `freestanding` rather
than `std` and `bin`.

The `build-freestanding` alias and the freestanding `CFLAGS` are declared in
`llvm-ir-jit/.cargo/config.toml`, and the alias refers to the target specification by a
relative path.
Both commands are therefore run from within `llvm-ir-jit/`.

```sh
cd llvm-ir-jit

# Freestanding static library
cargo build-freestanding
# Optimized build
cargo build-freestanding --release
```

The archive is placed at `target/x86_64-freestanding/debug/libdoss.a`, or
`target/x86_64-freestanding/release/libdoss.a` for an optimized build.

### Specialising for a Kernel

The build script accepts the system part of the target kernel through the
`TARGET_BITCODE` environment variable.
When it is set, the module is parsed at build time and the files derived from it are
linked into the archive, which specialises `libdoss.a` for that kernel.
The value is expanded, so `~` and `$VAR` may be used.
Leaving the variable unset yields a generic library.

```sh
# Build libdoss.a for the system part of the kernel it will be linked into
TARGET_BITCODE=sys.bc cargo build-freestanding --release
```

A kernel build typically drives this from its own makefiles, passing the `sys.bc` it
has just produced and copying the resulting archive next to `arch.a`.

**Note**: the build script is re-run whenever `TARGET_BITCODE` changes, so rebuilding
against a new kernel happens automatically.

## Branches

The two active lines of development build the compiler in different shapes.
Neither carries the workspace manifest, so on both branches `llvm-ir-jit` is a
stand-alone package: the commands below are run from within `llvm-ir-jit/` and every
path is relative to that directory.

### `dev`

A hosted build producing the `llvm-ir-jit` binary, which the default features
(`std`, `bin`) already select.
The binary is placed at `target/debug/llvm-ir-jit` and is the most convenient way to
inspect what the compiler does to a single module.

```sh
cd llvm-ir-jit

# Build the binary
cargo build
# Run it against a generated test input
cargo run -- -v ./test_inputs/main_return_42/test.bc
```

### `doss-dev`

The freestanding build described above, producing `libdoss.a`.
The binary remains available, but since `bin` is no longer a default feature it has to
be requested explicitly.

```sh
cd llvm-ir-jit

# Freestanding static library, specialised for a kernel
TARGET_BITCODE=sys.bc cargo build-freestanding --release
# The binary, for inspecting a module by hand
cargo run --bin llvm-ir-jit --no-default-features --features=bin -- -v ./test_inputs/main_return_42/test.bc
```

## Resources

* LLVM
	* [GitHub - llvm/llvm-project](https://github.com/llvm/llvm-project)
	* [LLVM Language Reference Manual](https://llvm.org/docs/LangRef.html)
	* [LLVM Bitcode File Format](https://www.llvm.org/docs/BitCodeFormat.html)
* Rust
	* [The Rust Programming Language](https://doc.rust-lang.org/stable/book/)
	* [The Cargo Book - Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
	* [The rustdoc book](https://doc.rust-lang.org/rustdoc/)
