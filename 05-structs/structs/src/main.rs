struct User {
    active: bool,
    // using String means the struct owns its properties
    // we can also use &str, but for that we need to know about lifetimes
    username: String,
    email: String,
    sign_in_count: i64,
}

// these are tuple structs that have unnamed fields
struct Point(i32, i32, i32);
struct Color(i32, i32, i32);

// we can also have unit-like structs, e.g. empty ones
struct AlwaysEqual;

fn main() {
    let mut user1 = User{
        username: String::from("username"),
        email: String::from("mail@example.com"),
        active: true,
        sign_in_count: 1,
    };

    println!("user email is {}", user1.email);

    // this is not possible if user1 is not defined with let mut
    user1.email = String::from("another@example.com");

    let user2 = build_user(String::from("username2"), String::from("yetanother@example.com"));

    let user3 = User{
        username: String::from("user3"),
        // this copied all values from user2 and only changes the username
        ..user2
    };

    // we cannot do this since user2.email is already owned by user3
    // println!("user2.email is {}", user2.email);

    // we can do that since bools live on the stack and are just copied
    println!("user2.active is {}", user2.active);

    let p = Point(1, 2, 3);
    let c = Color(3, 4, 5);

    // we need to specify the type when we deconstruct
    let Point(x, y, z) = p;

    let a = AlwaysEqual;
}

fn build_user(username: String, email: String) -> User {
    User{
        // we can do this since the names match
        username,
        email,
        active: true,
        sign_in_count: 1
    }
}
