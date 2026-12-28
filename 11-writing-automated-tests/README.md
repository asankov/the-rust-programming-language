# Chapter 11. Writing Automated Tests

Run via `cargo test`.

## Unit test

Unit tests live in the `src/` folder of our project.
They live either in the same file as the business logic or in a seperate one.

They are wrapped in their own module and wrapped with `#[cfg(test)` annotation that tells the compiler to only compile them when we run tests
and to not include them in the output binary.

Since the test module is a child module it can access all private parts of the parent module.

## Integration tests

They live in `tests/` folder.

They cannot access private properties of our business logic.
