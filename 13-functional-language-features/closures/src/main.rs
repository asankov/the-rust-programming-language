use std::thread;

#[derive(Debug, PartialEq, Clone, Copy)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Blue => num_blue += 1,
                ShirtColor::Red => num_red += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref1, giveaway1
    );

    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref2, giveaway2
    );

    let mut list = vec![1, 2, 3];

    // this borrows the reference immutably
    let mut borrows_muttably = || list.push(4);

    // a println is not allowed here, because no immutable borrow is allowed when a mutable one exists
    //
    // cannot borrow list as immutable because it is also borrowed as mutable
    // immutable borrow occurs here (rustc E0502)
    // println!("Before: {:?}", list);

    borrows_muttably();
    // we can still use it here, but now it's mutated
    println!("After: {:?}", list);

    let list = vec![1, 2, 3];
    println!("Before: {:?}", list);

    thread::spawn(move || println!("From thread: {:?}", list))
        .join()
        .unwrap();

    // a println is not allowed here, since the value is already moved:
    //
    // borrow of moved value: list
    // value borrowed here after move (rustc E0382)
    // hint: move occurs because `list` has type `Vec<i32>`, which does not implement the `Copy` trait
    // println!("After: {:?}", list);

}
