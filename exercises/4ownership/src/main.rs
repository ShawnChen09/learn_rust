// 2.2 Return values
// fn main() {
//     let s1 = String::from("hello");
// 
//     let (s2, len) = calculate_length(s1);
// 
//     println!("The length of '{s2}' is {len}.");
// }
// 
// fn calculate_length(s: String) -> (String, usize) {
//     let length = s.len();
// 
//     (s, length)
// }


// 2.1
// fn main() {
//     let s1 = gives_ownership();
// 
//     let s2 = String::from("hello");
// 
//     let s3 = takes_and_gives_back(s2);
// 
//     println!("{s1}");
//     println!("{s3}");
// }
// 
// fn gives_ownership() -> String {
//     let some_string = String::from("yours");
// 
//     some_string
// }
// 
// fn takes_and_gives_back(a_string:String) -> String {
//     a_string
// }


// 1. Basic Ownership Rule
// fn main() {
//     let s = String::from("hello"); // s actually store a pointer to point a heap 
//                                    // storing `h`, `e`, `l`, `l`, `o`
// 
//     takes_ownership(s);
// 
//     let x = 5;
// 
//     makes_copy(x);
// 
//     // println!("{s}"); // get a complie-time error
//     println!("{x}"); // OK
// }
// 
// fn takes_ownership(some_string: String) {
//     println!("{some_string}");
// }
// 
// fn makes_copy(some_string: i32) {
//     println!("{some_string}");
// }
