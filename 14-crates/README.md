# Chapter 14. More about Cargo and Crates.io

## Crates.io

Where people publish public packages to download and use.

Once published, package versions cannot be deleted, just yanked, which prevents them from being downloaded in new projects.

## Installing binaries

We can install binaries from binary packages using the `cargo install` command.

## Custom Commands

If inside our `$PATH` we have a binary named `cargo-something`, we can use that as a custom `cargo` command via `cargo something`.
