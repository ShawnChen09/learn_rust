// ex3
use std::io;
use std::collections::HashMap;

fn main(){
    let mut departments: HashMap<String, Vec<String>> = HashMap::new();

    println!("Start reading command");
    println!("Use 'Add _NAME_ to _DEPARTMENT_' format to insert list ot use 'quit' to stop reading");
    loop {
        let mut command: String = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        let cmd_vec: Vec<&str> = command.split_whitespace().collect();

        match &cmd_vec[..] {
            &["Add", name, "to", department] => departments.entry(department.to_string()).or_insert(Vec::new()).push(name.to_string()),
            &["quit"] => break,
            _ => println!("Use 'Add _NAME_ to _DEPARTMENT_' format to insert list ot use 'quit' to stop reading"),

        }
    }

    println!("{departments:?}");
}


// // ex2 
// use std::env;
// 
// fn main() {
//     let args: Vec<String> = env::args().collect();
// 
//     if args.len() > 1 {
//         let word = &args[1];
// 
//         let first: &str =  &word[0..1].to_lowercase();
// 
// 
//         let new_word = match first {
//             "a" | "e" | "i" | "o" | "u" => format!("{word}-hay"),
//             _ => {
//                 let rest: &str = &word[1..];
//                 format!("{rest}-{first}ay")
//             }
//         };
// 
//         println!("{new_word}");
// 
//     } else {
//         println!{"No word provided"};
//     }
// }


// // ex1
// use std::collections::HashMap;
// use rand::Rng;
// 
// fn main(){
//     let mut v: Vec<i32> = Vec::new();
// 
//     for _ in 1..=9 {
//         v.push(rand::thread_rng().gen_range(1..=10));
//     }
// 
//     v.sort();
// 
//     let median = find_median(&v);
//     let mode = find_mode(&v);
// 
//     println!("{v:?}");
//     println!("median: {median}");
//     println!("mode: {mode}");
// 
// }
// 
// fn find_median(v: &Vec<i32>) -> i32 {
//     let median_idx: usize = (v.len() - 1) / 2;
//     let median: &i32 = &v[median_idx]; 
// 
//     *median
// }
// 
// fn find_mode(v: &Vec<i32>) -> i32 {
//     let mut map = HashMap::new();
// 
//     for value in v {
//         let count = map.entry(value).or_insert(0);
//         *count += 1;
//     }
// 
//     let mut mode: i32 = 0;
//     let mut max_freq: i32 = 0;
// 
//     for (key, value) in map {
//         if value > max_freq {
//             mode = *key;
//             max_freq = value;
//         }
//     }
// 
//     mode
// }
