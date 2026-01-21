// // 6. Option (encode the cocept of null)
// // enum Option<T> { // already parts of standard library
// //     None, // so we can use None without Option::
// //     Some(T), // as well as Some(T)
// // }
// 
// let some_number = Some(5); // Option<i32>
// let some_char = Some("e"); // Option<char>
// 
// let absent_number: Option<i32> = None;


// // 5. Enum with impl
// enum Message {
//     Quit,
//     Move { x: i32, y: i32 },
//     Write(String),
//     ChangeColor(i32, i32, i32),
// }
// 
// impl Message {
//     fn call(&self) {
//         match self {
//             Message::Quit => println!("Quitting the application"),
//             Message::Move { x, y } => println!("Moving to position ({}, {})", x, y), 
//             Message::Write(text) => println!("Writing: {}", text),
//             Message::ChangeColor(r, g, b) => println!("Changing color to RGB({}, {}, {})", r, g, b),
//         }
//     }
// }
// 
// fn main() {
//     let m = Message::Write(String::from("hello"));
//     m.call();
// }


// // 4. Enum values - 3
// enum IpAddrKind {
//     V4(u8, u8, u8,u8),
//     V6(String),
// }
// 
// let home = IpAddr::V4(127, 0, 0, 1));
// let loopback = IpAddr::V6(String::from("::1"));


// // 3. Enum values - 2
// enum IpAddrKind {
//     V4(String),
//     V6(String),
// }
// 
// let home = IpAddr::V4(String::from("127.0.0.1"));
// 
// let loopback = IpAddr::V6(String::from("::1"));


// // 2. Enum values - 1
// enum IpAddrKind {
//     V4,
//     V6,
// }
// 
// struct IpAddr {
//     kind: IpAddrKind,
//     address: String,
// }
// 
// let home = IpAddr {
//     kind: IpAddrKind::V4,
//     address: String::from("127.0.0.1"),
// };
// 
// let loopback = IpAddr {
//     kind: IpAddrKind::V6,
//     address: String::from("::1"),
// };


// // 1. Defing an enum
// enum IpAddrKind {
//     V4,
//     V6,
// }
// 
// let four = IpAddrKind::V4;
// let six = IpAddrKind::V6;
// 
// fn route(ip_kind: IpAddrKind) {}
