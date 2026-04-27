# DOSS

A just-in-time compiler for entire operating systems, written in Rust.

On this branch `llvm-ir-parser` and `llvm-ir-jit` are two stand-alone packages rather
than members of a workspace, so there is no manifest at the repository root and every
`cargo` invocation is made from within one of the two crate directories.
Each of them documents its own workflow in its own `README.md`.

## Publication

*DOSS* is described in the following paper.

> Maximilian Ott, Phillip Raffeck, Volkmar Sieh, Wolfgang Schröder-Preikschat,
> Rüdiger Kapitza, Henriette Herzog, and Timo Hönig. 2026.
> DOSS: A Framework for Dynamic Operating-System Specialisation that came Just-in-Time.
> In *Proceedings of 27th ACM International Middleware Conference (MW ’26)*.

## Toolchain

Both crates are `#![no_std]` and rely on unstable language and library features, so a
**nightly** toolchain is mandatory.

Each crate pins the channel in its own `rust-toolchain.toml`, but `rustup` selects a
toolchain from the directory `cargo` is invoked in.
The repository root carries no such file, so a `cargo` call made from anywhere but a
crate directory falls back to the default toolchain, and a stable default fails before
any code is compiled.

```
error[E0554]: `#![feature]` may not be used on the stable release channel
 --> llvm-ir-parser/src/lib.rs:6:1
  |
6 | #![feature(lang_items)]
  | ^^^^^^^^^^^^^^^^^^^^^^^
```

```sh
rustup toolchain install nightly

# Inside a crate directory the pin applies
cd llvm-ir-jit && cargo build
# From anywhere else the channel has to be named
cargo +nightly build
```

## Embedding DOSS in an Operating System

For a hosted build the compiler is an ordinary library.
For use inside a kernel it is built freestanding and linked as the static library
`libdoss.a`.

### What the Operating System Has to Provide

*DOSS* is not tied to a particular kernel.
It expects a small set of callbacks, declared in `llvm-ir-jit/src/jit/callbacks.rs`,
covering thread identity and creation, preemption masking, dynamic memory, character
output, and halting and resuming the rest of the system while code is installed.
Reclamation of superseded code is epoch based, so the operating system is also asked
for the oldest epoch still in use.
Beyond the callbacks, the compiler assumes that kernel-level threads are not
arbitrarily preemptable and that the system part can be emitted as a bitcode module by
Clang.

### Building `libdoss.a`

The freestanding build produces the static library for the bare-metal target described
by `llvm-ir-jit/x86_64-freestanding.json`.
On this branch the crate is declared as `[lib] name = "doss"` with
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
cd llvm-ir-jit

# Build libdoss.a for the system part of the kernel it will be linked into
TARGET_BITCODE=sys.bc cargo build-freestanding --release
```

A kernel build typically drives this from its own makefiles, passing the `sys.bc` it
has just produced and copying the resulting archive next to `arch.a`.

**Note**: the build script declares `cargo::rerun-if-env-changed=TARGET_BITCODE`, so
`cargo` re-runs it when the variable changes.

## This Branch

`jit/refactoring-doss` is the freestanding build producing `libdoss.a`, described above.
The binary remains available, but since `bin` is not a default feature it has to be
requested explicitly.

```sh
cd llvm-ir-jit

# Freestanding static library, specialised for a kernel
TARGET_BITCODE=sys.bc cargo build-freestanding --release
# The binary, for inspecting a module by hand
cargo run --bin llvm-ir-jit --no-default-features --features=bin -- -v ./test_inputs/main_return_42/test.bc
```
