// // 5. Update a value
// use std::collections::HashMap;
// 
// fn main() {
//     let text = "hello world wonderful world";
//     
//     let mut map = HashMap::new();
//     
//     for word in text.split_whitespace() {
//         let count = map.entry(word).or_insert(0);
//         *count += 1;
//     }
//     
//     println!("{map:?}");
// }
// // Output:
// // {"wonderful": 1, "hello": 1, "world": 2}


// // 4. Overwrite a value
// use std::collections::HashMap;
// 
// let mut scores = HashMap::new();
//     
// scores.insert(String::from("Blue"), 10);
// println!("{scores:?}");
// scores.insert(String::from("Blue"), 25); // Overwrite
// println!("{scores:?}");
// scores.entry(String::from("Blue")).or_insert(50); // Add a key and value only if a key isn't
//                                                   // present
// println!("{scores:?}");
// // Output:
// // {"Blue": 10}
// // {"Blue": 25}
// // {"Blue": 25}


// // 3. Iterate a HashMap
// use std::collections::HashMap;
// 
// let mut scores = HashMap::new();
// 
// scores.insert(String::from("Blue"), 10);
// scores.insert(String::from("Yellow"), 50);
// 
// for (key, value) in &scores {
//     println!("{key}: {value}");
// }
// // Output:
// // Yellow: 50
// // Blue: 10


// // 2. Access values in a HashMap
// use std::collections::HashMap;
// 
// let mut scores = HashMap::new();
// 
// scores.insert(String::from("Blue"), 10);
// scores.insert(String::from("Yellow"), 50);
// 
// let team_name = String::from("Blue");
// let score = scores.get(&team_name).copied().unwrap_or(0);
 
 
// // 1. Create a HashMap
// use std::collections::HashMap;
// 
// let mut scores = HashMap::new();
// 
// scores.insert(String::from("Blue"), 10);
// scores.insert(String::from("Yellow"), 50);
// 
