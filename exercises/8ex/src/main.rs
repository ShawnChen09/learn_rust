// ex1
use std::{convert::TryFrom, collections::HashMap};
use rand::Rng;

fn main(){
    let mut v: Vec<i32> = Vec::new();

    for _ in 1..=9 {
        v.push(rand::thread_rng().gen_range(1..=10));
    }

    v.sort();

    let median_idx: i32 = ((v.len() - 1) / 2).try_into().unwrap();
    let median_idx: usize = usize::try_from(median_idx).expect("i32 value must be a valid usize");
    let median: &i32 = &v[median_idx]; 


    println!("{v:?}");
    println!("median: {median}");


    let mut map = HashMap::new();

    for value in v {
        let count = map.entry(value).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");

    let mut mode: i32 = 0;
    let mut max_freq: i32 = 0;
    for (key, value) in map {
        if value > max_freq {
            mode = key;
            max_freq = value;
        }
    }
    println!("mode: {mode}");

}

