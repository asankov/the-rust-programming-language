use crate::back_of_house::Breakfast;

// we define a new module like this
mod front_of_house;

mod back_of_house {
    // the Breakfast struct is public
    pub struct Breakfast {
        // the toast property is also public
        pub toast: String,

        // but the seasonal_fruit one is private
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast { toast: String::from(toast), seasonal_fruit: String::from("peaches") }
        }
    }

    fn fix_incorrect_order() {
        cook_order();

        super::deliver_order();
    }

    fn cook_order() {}
}

fn deliver_order() {}

use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    // absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // we can do this because of
    // use crate::front_of_house::hosting;
    hosting::add_to_waitlist();

    // relative path
    front_of_house::hosting::add_to_waitlist();

    // front_of_house is not public, but we can access it here, since it's our sibling

    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");

    // we cannot do that since Breakfast has private fields:
    //
    //  cannot construct Breakfast with struct literal syntax due to private fields
    //  private field seasonal_fruit that was not provided (rustc)
    //
    // let a = Breakfast{}

    // we cannot do that since seasonal_fruit is private
    // meal.seasonal_fruit = String::from("blueberries");


}
