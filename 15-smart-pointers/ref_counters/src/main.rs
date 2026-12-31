enum List {
    Cons(i32, Rc<List>),
    Nil,
}

#[derive(Debug)]
enum List2 {
    Cons(Rc<RefCell<i32>>, Rc<List2>),
    Nil,
}

use crate::List::{Cons, Nil};
use std::{
    cell::{Ref, RefCell},
    rc::{Rc, Weak},
};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("count after creating a = {}", Rc::strong_count(&a));

    // by using Rc::clone we increase the reference count of a, so that is it shared by b and c.
    // the compiler knows to only clean-up a when reference count is 0, similar to how garbage collector
    // works in other languages.
    let b = Cons(3, Rc::clone(&a));
    println!("count after creating b = {}", Rc::strong_count(&a));

    {
        let c = Cons(4, Rc::clone(&a));
        println!("count after creating c = {}", Rc::strong_count(&a));
    }

    println!("count after c goes out of scope = {}", Rc::strong_count(&a));

    // the implementation of the Drop trait automatically decreases the reference count of a pointer

    // Rc<T> allows a single value to have multiple owners, and the count ensures that the value remains valid as long
    // as atleast one owner still exists.
    // However, that data is still immutable, as mutability with multiple borrows might violate the borrowing rules.

    // By combining Rc and RefCell we can have multiple references to the same value and one of this reference can be mutable
    // (something not usually allowed)
    let value = Rc::new(RefCell::new(5));

    let a = Rc::new(List2::Cons(Rc::clone(&value), Rc::new(List2::Nil)));

    let b = List2::Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = List2::Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    *value.borrow_mut() += 10;

    println!("a after = {a:?}");
    println!("b after = {b:?}");
    println!("c after = {c:?}");

    // By combining Rc<T> and RefCell<T> it is possible to get memory leaks by creating circular dependencies
    // between objects which are never cleaned-up since they always reference each other.
    // We can prevent this by using Weak references, which are not taken into account when determining if an object needs to be freed.

    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );

    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });

        // downgrade creates a Weak reference
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

        println!(
            "branch strong = {}, weak = {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!(
            "leaf strong = {}, weak = {}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );

        println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    }

    // upgrade gives us an Option that we NEED to check if Some or None
    // since the Weak reference might be cleaned already
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
}

// Inferior mutability is a design patern that allows us to mutate data even when there are immutable references to that data.
// This is called unsafe code, since it doesn't depend on the compiler to check the rules.
// RefCell<T> implements this pattern.
// RefCell<T> itself is immutable, but the data inside is mutable.
//
pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T> LimitTracker<'a, T>
where
    T: Messenger,
{
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker {
            messenger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;

        let percentage_of_max = self.value as f64 / self.max as f64;

        if percentage_of_max >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage_of_max >= 0.9 {
            self.messenger
                .send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage_of_max >= 0.75 {
            self.messenger
                .send("Warning: You've used up over 75% of your quota!");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    struct MockMessenger {
        sent_messages: RefCell<Vec<String>>,
        // sent_messages: Vec<String>,
    }
    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger {
                sent_messages: RefCell::new(vec![]),
            }
        }
    }
    impl Messenger for MockMessenger {
        fn send(&self, msg: &str) {
            // this does not compile as self is borrowed as immutable here.
            // in order to borrow as mutable, we need to change application code for testing purposes, which is not a good idea
            //
            // Instead, we can use RefCell
            //
            // cannot borrow self.sent_messages as mutable, as it is behind a & reference
            // self is a & reference, so it cannot be borrowed as mutable (rustc E0596)
            //
            // self.sent_messages.push(String::from(msg));

            // RefCell allows us to borrow sent_messages as mutable.
            // We lose some compile-time guarantees here and this can fail at runtime,
            // but the trade-off is worth it in this case.
            self.sent_messages.borrow_mut().push(String::from(msg));

            // this code complies but will fail at runtime, since RefCell counts the number of mutable references and
            // does not allow it to become more than one
            // let mut one_borrow = self.sent_messages.borrow_mut();
            // let mut two_borrow = self.sent_messages.borrow_mut();

            // one_borrow.push(String::from(msg));
            // two_borrow.push(String::from(msg));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        let mock_messenger = MockMessenger::new();
        let mut limit_tracker = LimitTracker::new(&mock_messenger, 100);

        limit_tracker.set_value(80);

        // borrow gives us an immutable borrow of the RefCell value
        assert_eq!(mock_messenger.sent_messages.borrow().len(), 1);
    }
}
