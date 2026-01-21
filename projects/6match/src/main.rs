// 4. Catch-All patterns and _
// v1
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat(),
    7 => remove_fancy_hat(),
    other => move_player(other),
}

fn add_fancy_hat() {}
fn remove_fancy_hat() {}
fn move_player(num_spaces: u8) {}

// v2
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat(),
    7 => remove_fancy_hat(),
    _ => reroll(),
}

fn add_fancy_hat() {}
fn remove_fancy_hat() {}
fn reroll() {}

// v3
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat(),
    7 => remove_fancy_hat(),
    _ => (), // nothing happens
}

fn add_fancy_hat() {}
fn remove_fancy_hat() {}


// 3. Option<T> match Pattern
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i+1),
    }
}

let five = Some(5);
let six = plus_one(five);
let none = plus_one(None);

// 2. Patterns that bind to values
#[derive(Debug)]
enum UsState {
    Alabamn,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1, 
        Coin::Nickel => 5,
        Coin::Dime => 10, 
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        },
    }
}

fn main() {
    let coin1: Coin = Coin::Quarter(UsState::Alabamn);
    value_in_cents(coin1);
}

// // 1. Basic example
// enum Coin {
//     Penny,
//     Nickel,
//     Dime,
//     Quarter,
// }
// 
// fn value_in_cents(coin: Coin) -> u8 {
//     match coin {
//         Coin::Penny => {
//             println!("Lucky penny!");
//             1
//         }, 
//         Coin::Nickel => 5,
//         Coin::Dime => 10, 
//         Coin::Quarter => 25,
//     }
// }
