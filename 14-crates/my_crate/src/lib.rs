//! # My Crate
//!
//! my_crate is a collection of utilities.

// this re-exports the add_one so that it can be used by consumers without going to the sums module.
pub use self::sums::add_one;

pub mod sums {
    /// Adds one to the number given.
    ///
    /// # Examples
    ///
    /// ```
    /// let arg = 5;
    /// let answer = my_crate::add_one(arg);
    ///
    /// assert_eq!(answer, 6);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if x is equal to 68.
    pub fn add_one(x: i32) -> i32 {
        if x == 68 {
            panic!("Naughty, naughty.");
        }

        x + 1
    }
}
