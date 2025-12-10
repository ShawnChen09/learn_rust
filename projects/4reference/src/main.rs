// fn main() {
//     let mut s = String::from("hello world ");
// 
//     let word = first_word(&s);
//     let word2 = second_word(&s);
// 
//     println!("{word} {word2}");
//     s.clear()
// }
// 
// fn first_word(s: &str) -> &str {
//     let bytes = s.as_bytes();
// 
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &s[..i];
//         }
//     }
// 
//     &s
// }
// 
// fn second_word(s: &String) -> &str {
//     let bytes = s.as_bytes();
//     let mut first_space = None;
// 
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             if first_space.is_none() {
//                 first_space = Some(i);
//             } else {
//                 return &s[first_space.unwrap() + 1..i];
//             }
//         }
//     }
// 
//     &s
// }


// 3. Dangling (a pointer refer a location in memory that have been release)
// fn dangle() -> &String {
//     let s = String::from("hellp");
// 
//     &s
// }


// 2. mut referenece
// fn main() {
//     let mut s1 = String::from("hello");
// 
//     change(&mut s1);
// }
// 
// fn change(s: &mut String) {
//     s.push_str(", world");
// }


// 1. Basic Reference
// fn main() {
//     let s1 = String::from("hello");
// 
//     let len = calculate_length(&s1);
// 
//     println!("The length of '{s1}' is {len}.");
// }
// 
// fn calculate_length(s: &String) -> usize {
//     s.len()
// }
