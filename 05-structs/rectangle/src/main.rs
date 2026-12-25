#[derive(Debug)]
struct Rectangle {
    w: u32,
    h: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.w * self.h
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.w > other.w && self.h > other.h
    }

    // This function does not accept self, so it is called like this:
    //  Rectangle::square(x)
    fn square(size: u32) -> Self {
        Self {
            w: size,
            h: size,
        }
    }
}

fn main() {
    let r = Rectangle{w: dbg!(30*2), h: 50};
    dbg!(&r);
    println!("The area of {r:#?} is {}", r.area());
}
