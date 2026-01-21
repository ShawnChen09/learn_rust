// More
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            // --snip--
        }
    }
}

// v1 (basic if let)
fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old, for America!"))
        } else {
            Some(format!("{state:?} is relatively new."))
        }
    } else {
        None
    }
}

// v2 (if let + return early)
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

// v3 (let...else)
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}


// 2.
// Instead of exhaustive checking ...
let mut count = 0;
match coin { //recall the `Coin` enum defination
    Coin::Quarter(state) => println!("State quarter from {state:?}!"),
    _ => count += 1,
}

// you can do this for conciseness
let mut count = 0;
if let Coin::Quarter(state) = coin {
    println!("State quarter from {state:?}!"),
} else {
    count += 1;
}


// 1. 
// Instead of exhaustive checking ...
let config_max = Some(3u8);
match config_max {
    Some(max) => println!("The maximum is configured to be {max}"),
    _ => (),
}

// you can do this for conciseness
let config_max = Some(3u8);
if let Some(max) = config_max {
    println!("The maximum is configured to be {max}}");
}

