// 5. Iterate strings
for c in "hi".chars() {
    println!("{c}");
}
// Output:
// h
// i

for c in "hi".bytes() {
    println!("{c}");
}
// Output:
// 104
// 105


// // 4. Index into strings
// let s1 = String::from("hi");
// let h = &s1[0];
// 
// 
// // 3. Concatenate with `+`
// let s1 = String::from("Hello");
// let s2 = String::from(", world!");
// let s3 = s1 + &s2; // note: s1 has been moved here and can't be used
// 
// let s1 = String::from("tic");
// let s2 = String::from("tac");
// let s3 = String::from("toe");
// 
// let s = s1 + "-" + &s2 + "-" + &s3;
// let s = format!("{s1}-{s2}-{s3}"); // also sets s to "tic-tac-toe", but doesn't take ownership of
//                                    // any of its parameters
// 
// 
// // 3. Update a String
// let mut s = String::from("foo");
// s.push_str("bar"); // s will contain "foobar"
// 
// let mut s1 = String::from("foo");
// let s2 = "bar";
// s1.push_str(s2); // s1 will contain "foobar"
// println!("s2 is {s2}"); // "bar"
// 
// let mut s1 = String::from("lo");
// s.push("l"); // `push` take single character as a parameter
// 
// 
// // 1. Create a String
// let mut s = String::new();
// 
// let data = "initial contents";
// let s = data.to_string();
// 
// let s = "initial contents".to_string();
// 
// let s = String::from("initial contents");
