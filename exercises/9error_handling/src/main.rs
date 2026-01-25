// 10. Define a custom type (Recall of guessing game in CH2)
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess{ value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}


// 9. Even shorter !?
use std::fs;
use std::io;

fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}


// 8. Even shorter ...
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();
    File::open("hello.txt")?.read_to_string(&mut username)?;
    Ok(username)
}


// 7. Shorter ver of propagating errors with `?`
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}


// 6. Propagate errors
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(error) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}


// // 5. Shortcut for panic!
// use std::fs::File;
// 
// // method 1
// fn main() {
//     let greeting_file_result = File::open("hello.txt").unwrap();
// }
// 
// // method 2
// fn main() {
//     let greeting_file_result = File::open("hello.txt")
//         .expect("hello.txt should be included in this project");
// }


// // 4. Matching on different errors
// use std::fs::File;
// use std::io::ErrorKind;
// 
// fn main() {
//     let greeting_file_result = File::open("hello.txt");
// 
//     let greeting_file = match greeting_file_result {
//         Ok(file) => file,
//         Err(error) => match error.kind() {
//             ErrorKind::NotFound => match File::create("hello.txt") {
//                 Ok(fc) => fc,
//                 Err(e) => panic!("Problem creating the file: {e:?}"),
//             },
//             _ => {
//                 panic!("Problem opening the file: {error:?}");
//             }
//         },
// 
//     };
// }


// // 3. Recoverable errors with `Result<T, E>`
// use std::fs::File;
// 
// fn main() {
//     let greeting_file_result = File::open("hello.txt");
// 
//     let greeting_file = match greeting_file_result {
//         Ok(file) => file,
//         Err(error) => panic!("Problem opening the file: {error:?}"),
//     };
// }


// // 2. One more example for unrecoverable errors
// fn main() {
//     let v = vec![1, 2, 3,];
// 
//     v[99];
// }


// // 1. Unrecoverable errors with `panic!`
// fn main() {
//     panic!("crash and burn");
// }
