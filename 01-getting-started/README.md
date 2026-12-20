# Chapter 1. Getting Started

## Macros

`println!` is a macro.
That is indicated by the `!`.

Macros are a way to write code that generates code to extend Rust syntax.

## Compilation

Code is complied by using the compiler - `rustc`:

```console
rustc main.rs
```

that outputs an executable - `main`.

## Cargo

Cargo is Rust's build system and package manager.

We can create a new Rust project using `cargo new <name>`.
This creates a directory with the project name.
Inside there is `src/` folder for the source code, a `Cargo.toml` file for configuration, `Cargo.lock` - a lockfile, and initializes a Git repository (unless already in one.)

`cargo build` builds the project and creates a binary inside `target/debug/` folder.

`cargo build --release` build the code for productions.
It takes longer to build it, but it produces a binary which is optimized for production usage.

`cargo run` does the same but it also runs the executable in one go.

`cargo check` checks the code compiles, but does not produce an executable.
It is faster than `cargo build`.
