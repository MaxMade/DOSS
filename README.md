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
At least `1.100.0-nightly` is required, as the sources use `Step::forward_overflowing`
and the `try_update` method of the atomic types.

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

## This Branch

`jit/refactoring` is a hosted build producing the `llvm-ir-jit` binary, which the
default features (`std`, `bin`) already select.
The binary is placed at `target/debug/llvm-ir-jit` and is the most convenient way to
inspect what the compiler does to a single module.

```sh
cd llvm-ir-jit

# Build the binary
cargo build
# Run it against a generated test input
cargo run -- -v ./test_inputs/main_return_42/test.bc
# Stop after code generation and keep the assembly
cargo run -- -v -S -o test.s ./test_inputs/main_return_42/test.bc
```
