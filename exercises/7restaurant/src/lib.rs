// Separate modules into files
mod front_of_house;

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}


// // 12. Import items with Glob (*) operator
// use std::collections::*;
// 
// 
// // 11. Nested paths to clean up `use` lists
// use std::cmp::Ordering;
// use std::io;
// // ->
// use std::{cmp::Ordering, io};
// 
// 
// use std::io;
// use std::io::Write;
// // ->
// use std::io::{self, Write};
// 
// 
// // 10. Re-exporting names with `pub use`
// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }
// 
// pub use crate::front_of_house::hosting; // making hosting available for external code
// 
// pub fn eat_at_restaurant(){
//     hosting::add_to_waitlist();
// }
// 
// // 9. Rename with `as`
// use std::fmt::Result;
// use std::io::Result as IoResult;
// 
// fn function1() -> Result {
//     // --snip--
// }
// 
// fn function2() -> IoResult<()> {
//     // --snip--
// }
// 
// 
// // 8. Exception if we’re bringing two items with the same name
// use std::fmt;
// use std::io;
// 
// fn function1() -> fmt::Result {
//     // --snip--
// }
// 
// fn function2() -> io::Result<()> {
//     // --snip--
// }
// 
// 
// // 7. when bringing in structs, enums, it’s idiomatic to specify the full path.
// use std::collections::HashMap;
// 
// fn main() {
//     let mut map = HashMap::new();
//     map.insert(1, 2);
// }
// 
// 
// // 6. Bring paths into scope with `use`
// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }
// 
// use crate::front_of_house::hosting; // idiomatic way
// // use crate::front_of_house::hosting::add_to_waitlist;
// 
// pub fn eat_at_restaurant(){
//     hosting::add_to_waitlist(); // idiomatic way
//     // add_to_waitlist // confusing with locally defined
// }

// // 5. Making Enums public
// mod back_of_house {
//     pub enum Appetizer { // all of its variants are public too
//         Soup,
//         Salad,
//     }
// 
// pub fn eat_at_restaurant() {
//     let order1 = back_of_house::Appetizer::Soup;
//     let order2 = back_of_house::Appetizer::Salad;
// }
// 
// 
// // 4. Making Structs public
// mod back_of_house {
//     pub struct Breakfast {
//         pub toast: String,
//         seasonal_fruit: String,
//     }
// 
//     impl Breakfast {
//         pub fn summer(toast: &str) -> Breakfast {
//             Breakfast {
//                 toast: String::from(toast),
//                 seasonal_fruit: String::from("peaches"),
//             }
//         }
//     }
// }
// 
// pub fn eat_at_restaurant() {
//     // Order a breakfast in the summer with Rye toast.
//     let mut meal = back_of_house::Breakfast::summer("Rye");
//     // Change our mind about what bread we'd like.
//     meal.toast = String::from("Wheat");
//     println!("I'd like {} toast please", meal.toast);
// 
//     // Only chef can decide seasonal fruit, you are a customer
//     // meal.seasonal_fruit = String::from("blueberries");
// }


// // 3. super as ..
// fn deliver_order() {}
// 
// mod back_of_house {
//     fn fix_incorrect_order() {
//         cook_order();
//         super::deliver_order();
//     }
// 
//     fn cook_order() {}
// }


// // 2. call the function
// mod front_of_house {
//     pub mod hosting { // hide inner by default, use `pub` to make it public
//         pub fn add_to_waitlist() {} // also need pub for this
//     }
// }
// 
// pub fn eat_at_restaurant() {
//     // Absolute path
//     crate::front_of_house::hosting::add_to_waitlist();
// 
//     // Relative path
//     front_of_house::hosting::add_to_waitlist();
// }

// // 1. Write a library crate
// mod front_of_house {
//     mod hosting {
//         fn add_to_waitlist() {}
// 
//         fn seat_at_table() {}
//     }
// 
//     mod serving {
//         fn take_order() {}
// 
//         fn serve_order() {}
// 
//         fn take_payment() {}
//     }
// }

// The module tree
// crate
//  └── front_of_house
//      ├── hosting
//      │   ├── add_to_waitlist
//      │   └── seat_at_table
//      └── serving
//          ├── take_order
//          ├── serve_order
//          └── take_payment
