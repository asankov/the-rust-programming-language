# Chapter 13. Functional Language Features: Iterators and Closures

## Closures

Anonymous functions that can be stored in variables or passed as function arguments.

Closures don't usually have type-annotations as they are not needed, but they can have them:

```rust
let expensive_closure = |num: u32| -> u32 {
    println!("calculating slowly...");
    thread::sleep(Duration::from_secs(2));
    num
};
```

Closures infer the type the first time they are used.

```rust
// this closure just returns the value it is passed, but it has no type.
let example_closure = |x| x;

// now what we use it with a String, it infers the type of x to be a String.
let s = example_closure(String::from("hello"));
// and this call is not valid, since it expects a String.
// let n = example_closure(5);
```

Closures can do either of borrow muttably, borrow immutably or take ownership:

```rust
let list = vec![1, 2, 3];

// this borrows the reference immutably
let only_borrows = || println!("From closure: {}", list);

println!("Before: {}", list);
only_borrows();
// we can still use it here
println!("After: {}", list);
```

```rust
let mut list = vec![1, 2, 3];

// this borrows the reference immutably
let mut borrows_muttably = || list.push(4);

// a println is not allowed here, because no immutable borrow is allowed when a mutable one exists

borrows_muttably();
// we can still use it here, but now it's mutated
println!("After: {:?}", list);
```

Here we give ownership of `list` to the new thread.
That is required, since otherwise the value of list might change or go away (if main thread finished before the new one).

```rust
use std::thread;

let list = vec![1, 2, 3];
println!("Before defining closure: {:?}", list);

thread::spawn(move || println!("From thread: {:?}", list))
    .join()
    .unwrap();
```

## Closure traits

Depending on the closure behaviour (whether it mutates its captured values, whether it moves them out of the closure, etc.) a closure can implement one or many traits.
These traits are:

- `FnOnce` - a closure that can be called once. All closures implemented this trait. A closure that moves its captured value out of the closure implements this trait only.
- `FnMut` - a closure that don't move captured values outside of the closure, but *might* mutate the captured values. These closures can be called more than once.
- `Fn` - a closure that don't move captured values, don't mutate captured values or don't capture anything from the environment at all. These can be called multiple times and concurrently.

**Example:** `unwrap_or_else` accepts a `FnOnce` closure.
That means every closure is accepted there.

**Example:** `sort_by_key` on slices accepts a `FnMut` since it will be called multiple times.

```rust
let mut sort_operations = vec![];
let value = String::from("closure called");

list.sort_by_key(|r| {
    sort_operations.push(value);
    r.width
});
```

This closure only implements `FnOnce` since it captures `value` and then moves it out of itself (by pushing it to `sort_operations`).
The compiler wouldn't allow that code to compile.

This can be fixed by copying `value`:

```rust
let mut sort_operations = vec![];
let value = String::from("closure called");

list.sort_by_key(|r| {
    sort_operations.push(value.copy());
    r.width
});
```

or better, by capturing a mutable reference to another variable:

```rust
let mut num_sort_operations = 0;
list.sort_by_key(|r| {
    num_sort_operations += 1;
    r.width
});
```

This captures a mutable reference to `num_sort_operations`, hence it implements the `FnMut` trait, which allows it to be used by `sort_by_key`.

## Iterators

Iterators allow us to perform tasks on a sequence of items in turn.

Iterators are lazy.

This code does nothing:

```rust
let v1 = vec![1, 2, 3];

let v1_iter = v1.iter();
```

until we use it:

```rust
let v1 = vec![1, 2, 3];

let v1_iter = v1.iter();

for val in v1_iter {
    println!("{}", val);
}
```

`iter` returns an iterator that returns immutable references.

`iter_mut` returns an iterator that returns mutable references.

`into_iter` returns an iterator that returns owned values.

## Performance cost

Performance of loops and iterators is almost the same on benchmarks.

Iterators, although a high-level feature compile to the low-level code that we'd write by hand.
They are a zero-cost abstraction.
