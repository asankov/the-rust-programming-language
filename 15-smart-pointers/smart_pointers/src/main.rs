use std::ops::{Deref, DerefMut};

enum List {
    // Cons(i32, List) is not allowed, since its recursive and the compiler cannot know the size needed to store it.
    // Boxing it solves this problem since the compiler knows the size of the box that will go on the stack.
    // The actual value, e.g. the List inside the Box will go on the heap and be referenced by the Box.
    //
    // Box<T> has no overhead. It also implemented the Deref and Drop trait so that it can be treated as a reference and cleaned-up
    // when it goes out of scope.
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    let b = Box::new(5);
    println!("b = {}", b);

    let _list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));

    let x = 5;
    // we create y as a reference to x
    let y = &x;

    assert_eq!(5, x);
    // we dereference y to go to the actual value it is pointing to
    assert_eq!(5, *y);

    // we can achieve the same with a Box
    let yy = Box::new(x);
    assert_eq!(5, *yy);

    let yyy = MyBox::new(x);
    // This would not compile, until we implement the Deref trait for MyBox
    //
    // type MyBox<{integer}> cannot be dereferenced
    // can’t be dereferenced (rustc E0614)
    //
    // With the Deref trait, rust actually ran this code:
    //
    // assert_eq!(5, *(yyy.deref()));
    assert_eq!(5, *yyy);

    // Rust does deref coercion which means that it automatically calls deref as needed.
    // This is why the following code works:
    let m = MyBox::new(String::from("Rust"));
    hello(&m);
    // &m is of type &MyBox
    // while hello expects &str
    // Rust does deref coercion which means it calls deref once to transfor MyBox<String> to String
    // and then again to transform String to &str (implemented by the standard library)
    // so this call is the same as
    hello(m.deref().deref());
    // or as
    hello(&(*m)[..]);
    // but that one is very hard to read
    //
    // This is all done in compile time, so there is no runtime penalty.

    // we cannot call this directly, since Rust would automatically call it
    // and it can cause a drouble free error if Rust tries to cleanup something
    // which is already cleaned-up
    //
    // m.drop()
    drop(m);
}

fn hello(s: &str) {
    println!("hello, {}", s);
}

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// drop is called when the reference is going out of scope
// it can used for cleanup of resources, etc.
impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        println!("Dropping MyBox");
    }
}

// we can do the same for mutable dereference
//
// Rust will do deref coercion in 3 cases:
// - from &T to &U when T: Deref<Target=U>
// - from &mut T to &mut U when T: DerefMut<Target=U>
// - from &mut T to &U when T: Deref<Target=U>
//
// It cannot transfor an immutable ref to a mutable one, because it cannot determine that is safe to do,
// (since we can only have one mutable reference at a time, enforced by the compiler)
// hence why we need DerefMut to do that, but we only need Deref to transform a mutable to an immutable one.
impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
