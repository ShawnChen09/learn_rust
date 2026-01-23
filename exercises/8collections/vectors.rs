// 6. Store multiple types in a vector using an enum
enum SpreadsheetCell{
    Int(i32),
    Float(f64),
    Text(String),
}

let row = vec![
    SpreadsheetCell::Int(3),
    SpreadsheetCell::Float(4.20),
    SpreadsheetCell::Text(String::from("blue"),
];


// 5. Iterate values in a vector
let v = vec![100, 32, 57];
for i in &v {
    println!("{i}");
}

let mut v = vec![100, 32, 57];
for i in &mut v {
    *i += 50;
}

// 4. Recall the borrowing rule (mutable and immutable references can't be in the same scope)
let mut v = vec![1, 2, 3, 4, 5];

let first = &v[0]; // immutable borrow

v.push(6); // mutable borrow

println!("The first element is: {first}"); // use immutable borrow


// 3. Reading elements of vectors
let v = vec![1, 2, 3, 4, 5];

let third: &i32 = &v[2];
println!("The third element is {third}");

let third: Option<&i32> = v.get(2);
match third {
    Some(third) => println!("The third element is {third}"),
    None => println!("There is no third element."),
}

let does_not_exist = &v[100]; // raise error
let does_not_exist = v.get(100); // work well


// 2. Update a vector
let mut v = Vec::new();

v.push(5);
v.push(6);
v.push(7);
v.push(8);


// 1. Create a vector
let v: Vec<i32> = Vec::new(); // specify the type to store
let v = vec![1, 2, 3]; // let Rust infer the type
