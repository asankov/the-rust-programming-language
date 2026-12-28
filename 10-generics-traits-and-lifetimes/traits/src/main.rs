use std::fmt::{Display, format};

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

struct SocialMediaPost {
    username: String,
    content: String,
}

trait Summary {
    // This means all types that implement this trait need to provide an implementation:
    // fn summarize(&self) -> String;

    // This is a default implementation of this method, which means that types do not need to provide one
    fn summarize(&self) -> String {
        String::from("Read more...")
    }
}

impl Summary for NewsArticle {
    // now NewsArticle will use the default implementation of this trait

    // fn summarize(&self) -> String {
    //     format!("{} by {} on {}", self.headline, self.author, self.location)
    // }
}

impl Summary for SocialMediaPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn main() {
    let post = SocialMediaPost {
        username: String::from("asankov"),
        content: String::from(""),
    };
    println!("{}", post.summarize());
}

// We can call notify function with every type that implements the Summary trait
fn notify(item: &impl Summary) {
    println!("Breaking news: {}", item.summarize());
}

// This is a generic function, but the generic type is limited to types implementing the Summary trait.
// This is called a trait boundary.
fn notify_g<T: Summary>(item: &T) {
    println!("Breaking news: {}", item.summarize());
}

// We can combine traits like this
fn notify2(item: &(impl Summary + Display)) {}

// or for generic types like this:
fn notify2_g<T: Summary + Display>(item: &T) {}

// we can use where clause to make this look a bit better:

fn notify2_g2<T>(item: &T)
where
    T: Summary + Display,
{
}

// we can also return a trait:

fn return_summarizable() -> impl Summary {
    return NewsArticle{
        headline: String::from(""),
        author: String::from(""),
        location: String::from(""),
        content: String::from(""),
    }
}

// however, this doesn't work:
//
// fn returns_summarizable(switch: bool) -> impl Summary {
//     if switch {
//         NewsArticle {
//             headline: String::from(
//                 "Penguins win the Stanley Cup Championship!",
//             ),
//             location: String::from("Pittsburgh, PA, USA"),
//             author: String::from("Iceburgh"),
//             content: String::from(
//                 "The Pittsburgh Penguins once again are the best \
//                  hockey team in the NHL.",
//             ),
//         }
//     } else {
//         SocialMediaPost {
//             username: String::from("horse_ebooks"),
//             content: String::from(
//                 "of course, as you probably already know, people",
//             ),
//             reply: false,
//             repost: false,
//         }
//     }
// }

// we can conditionally implement traits on generic types

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// this only implements the cmpl_display function if T implements Display + PartialOrg traits.
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

// we can also provide blanket implementation for each type that implements a given trait
//
// This is from the standard library and what it means is that it implement the ToString trait
// for each type that already implements the Display trait
//
// impl<T: Display> ToString for T {
//     // --snip--
// }
