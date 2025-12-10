use std::io;

fn main() {
    // // Mutability
    // let mut x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // // println!("The value of x is: {x}");


    // // Constants
    // const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    // println!("3 hours is {THREE_HOURS_IN_SECONDS} seconds");


    // // Shadowing
    // let x = 5;

    // let x = x + 1;

    // {
    //     let x = x * 2;
    //     println!("The value of x in the inner scope is: {x}");
    // }

    //  println!("The value of x is: {x}");


    // // let vs mut

    // let spaces = "   ";
    // let spaces = spaces.len(); // can change type

    // let spaces = "   ";
    // spaces = spaces.len(); // get a compile-time error


    // // Floating-Point Types
    // let x = 2.0; // f64

    // let y: f32 = 3.0; // f32


    // // Numeric Operations
    // // addition
    // let sum = 5 + 10;

    // // subtraction
    // let difference = 95.5 - 4.3;

    // // multiplication
    // let product = 4 * 30;

    // // division
    // let quotient = 56.7 / 32.2;
    // let truncated = -5 / 3; // Results in -1

    // // remainder
    // let remainder = 43 % 5;


    // // The Boolean Type
    // let t = true;

    // let f: bool = false; // with explicit type annotation


    // // The Character Type
    // let c = 'z';
    // let z: char = 'Z'; // with explicit type annotation
    // let heart_eyed_cat = "U+1F63B";


    // // The Tuple Type
    // let tup: (i32, f64, u8) = (500, 6.4, 1);

    // let (x, y, z) = tup;

    // println!("The value of x is: {x}");
    // println!("The value of y is: {y}");
    // println!("The value of z is: {z}");

    // let five_hundred = tup.0;

    // let six_point_four = tup.1;

    // let one = tup.2;

    // println!("The value of x is: {five_hundred}");
    // println!("The value of y is: {six_point_four}");
    // println!("The value of z is: {one}");


    // // The Array Type
    // let a = [1, 2, 3, 4, 5];
    // let a: [i32; 5] = [1, 2, 3, 4, 5];
    // let a = [3; 5]; // the same as `let a = [3, 3, 3, 3, 3];
    // let first = a[0];
    // let second = a[1];

    // let month = ["January", "February", "March", "April", "May", "June", "July",
    //              "August", "September", "October", "November", "December"];


    // // Array Element Access
    // let a = [1, 2, 3, 4, 5];

    // println!("Please enter an array index.");

    // let mut index = String::new();

    // io::stdin()
    //     .read_line(&mut index)
    //     .expect("Failed to read line");

    // let index: usize = index
    //     .trim()
    //     .parse()
    //     .expect("Index entered was not a number");

    // let element = a[index];

    // println!("The value of the element at index {index} is: {element}");

}
