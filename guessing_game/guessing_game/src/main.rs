// use std::io;
// use std::cmp::Ordering;
// use rand::Rng;

// fn main() {
//     println!("Guess the number!");

//     let secret_number = rand::thread_rng().gen_range(1..=100);

//     loop {
//         println!("Please input your guess.");
        
//         let mut guess = String::new();
//         io::stdin()
//             .read_line(&mut guess)
//             .expect("Failed to read line");
    
//         let guess: u32 = match guess.trim().parse() {
//                 Ok(num) => num,
//                 Err(_) => continue,
//             };   
    
//         println!("You guessed:{}", guess); 
    
//         match guess.cmp(&secret_number) {
//             Ordering::Less => println!("Too small!"),
//             Ordering::Greater => println!("Too big!"),
//             Ordering::Equal => { 
//                 println!("You win!");
//                 break;
//             }
//         }
//     }
// }


// fn main() {
//     let mut x = 5;
//     println!("The value of x is: {x}");
//     x = 6;
//     println!("The value of x is: {x}");
// }  

// const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;



// use std::io;

// fn main() {
//     let a = [1, 2, 3, 4, 5];

//     println!("Please enter an array index.");

//     let mut index = String::new();

//     io::stdin()
//         .read_line(&mut index)
//         .expect("Failed to read line");

//     let index: usize = index
//         .trim()
//         .parse()
//         .expect("Index entered was not a number");

//     let element = a[index];

//     println!("The value of the element at index {index} is: {element}");
// }


// fn another_function(x: i32) {
//     println!("The value of x is: {x}");
// }

// fn main() {
//     another_function(5);
// }



// fn print_labeled_measurement(value: i32, unit_label: char) {
//     println!("The measurement is: {value}{unit_label}");
// }
// fn main() {
//     print_labeled_measurement(5, 'h');
// }



// in writing functions, you need to write the type
// fn f(x: i64) {
//     println!("{x}");
// }

// fn main() {
//     f(0);
// }

// fn main() {
//     let x = (let y = 6);
// }

// fn main() {
//     let y = {
//         let x = 3;
//         x + 1 //expressions do not have semicolons
//     };

//     println!("The value of y is: {y}");
// }



// function when nothing is called

// fn five() -> i32 {
//     5
// }

// fn main() {
//     let x = five();

//     println!("The value of x is: {x}");
// }



// fn plus_one(x: i32) -> i32 {
//     x + 1
// }

// fn main() {
//     let x = plus_one(5);

//     println!("The value of x is: {x}");
// }


// fn main() {
//     let number = 3;

//     if number < 5 {
//         println!("condition was true");
//     } else {
//         println!("condition was false");
//     }
// }


// fn main() {
//     let number = 3;

//     if number != 0 {
//         println!("number was something other than zero");
//     }
// }


// fn main() {
//     let number = 6;

//     if number % 4 == 0 {
//         println!("number is divisible by 4");
//     } else if number % 3 == 0 {
//         println!("number is divisible by 3");
//     } else if number % 2 == 0 {
//         println!("number is divisible by 2");
//     } else {
//         println!("number is not divisible by 4, 3, or 2");
//     }
// }


// fn main() {
//     loop {
//         println!("again!");
//     }
// }

// fn main() {
//     let mut count = 0;
//     'counting_up: loop {
//         println!("count = {count}");
//         let mut remaining = 10;

//         loop {
//             println!("remaining = {remaining}");
//             if remaining == 9 {
//                 break;
//             }
//             if count == 2 {
//                 break 'counting_up;
//             }
//             remaining -= 1;
//         }

//         count += 1;
//     }
//     println!("End count = {count}");
// }


// fn main() {
//     let a = [10, 20, 30, 40, 50];

//     for element in a {
//         println!("the value is: {element}");
//     }
// }

// fn add_suffix(mut name: String) -> String {
//     name.push_str(" Jr.");
//     name
// }

// fn main() {
//     let first = String::from("Ferris");
//     let full = add_suffix(first);
//     println!("{full}");
// }


// fn main() {
//     let first = String::from("Ferris");
//     let first_clone = first.clone();
//     let full = add_suffix(first_clone);
//     println!("{full}, originally {first}");
// }

// fn add_suffix(mut name: String) -> String {
//     name.push_str(" Jr.");
//     name
// }


// fn add_suffix (mut s: String ) -> String{
//      s.push_str(" world");
//      s
// }

// fn main(){
//     let s = String::from("hello");
//     let s2 = add_suffix(s);
//     println!("{}", s2);
// }

// fn main() {
//     let m1 = String::from("Hello");
//     let m2 = String::from("world");
//     greet(m1, m2);
//     let s = format!("{} {}", m1, m2); // Error: m1 and m2 are moved
// }

// fn greet(g1: String, g2: String) {
//     println!("{} {}!", g1, g2);
// }


// fn main() {
//     let m1 = String::from("Hello");
//     let m2 = String::from("world");
//     let (m1_again, m2_again) = greet(m1, m2);
//     let _s = format!("{} {}", m1_again, m2_again);
// }

// fn greet(g1: String, g2: String) -> (String, String) {
//     println!("{} {}!", g1, g2);
//     (g1, g2)
// }

// fn main() {
//     let m1 = String::from("Hello");
//     let m2 = String::from("world");
//     greet(&m1, &m2); // note the ampersands
//     let _s = format!("{} {}", m1, m2);
// }

// fn greet(g1: &String, g2: &String) { // note the ampersands
//     println!("{} {}!", g1, g2);
// }

// fn main() {
//     let mut x: Box<i32> = Box::new(1);
//     let a: i32 = *x;         // *x reads the heap value, so a = 1
//     *x += 1;                 // *x on the left-side modifies the heap value,
//                              //     so x points to the value 2
    
//     let r1: &Box<i32> = &x;  // r1 points to x on the stack
//     let b: i32 = **r1;       // two dereferences get us to the heap value
    
//     let r2: &i32 = &*x;      // r2 points to the heap value directly
//     let c: i32 = *r2;    // so only one dereference is needed to read it
//     }


// fn main() {
//     let mut v: Vec<i32> = vec![1, 2, 3];
//     // let num = v[2]; // Copy the value instead of taking a reference
//     v.push(4);      // No conflict since `num` is not a reference
//     println!("elements are {:?}", v);
// }



// let mut v: Vec<i32> = vec![1, 2, 3];

// let num: &i32 = &v[2];

// println!("Third element is {}", *num);
// println!("Again, the third element is {}", *num);

// v.push(4);

// fn first_or(strings: &Vec<String>, default: &String) -> &String {
//     if strings.len() > 0 {
//         &strings[0]
//     } else {
//         default
//     }
// }

// fn main() {
//     let strings = vec![];
//     let default = String::from("default");
//     let s = first_or(&strings, &default);
//     drop(default);
//     println!("{}", s);
// }


// fn return_a_string() -> &String {
//     let s = String::from("Hello world");
//     let s_ref = &s;
//     s_ref
// }

// fn main(){
//     println!(return_a_string())



// }

// fn main() {
//     let x = 5; // Stored on the stack
//     let y = Box::new(5); // Stored on the heap
    
//     println!("x = {}, y = {}", x, *y); // Access y by dereferencing
// }


// fn return_a_string() -> String {
//     let s = String::from("Hello world");
//     s
// }


// fn stringify_name_with_title(name: &mut Vec<String>) -> String {
//     name.push(String::from("Esq."));
//     let full = &name.join(" ");
//     full
// }


// fn stringify_name_with_title(name: &mut Vec<String>) -> String {
//     name.push(String::from("Esq."));
//     let full = name.join(" ");
//     full
// }


// fn stringify_name_with_title(name: &Vec<String>) -> String {
//     let mut name_clone = name.clone();
//     name_clone.push(String::from("Esq."));
//     let full = name_clone.join(" ");
//     full
// }
// fn main(){
//     let name: Vec<String> ="go home"
//         .split_whitespace()
//         .map(String::from)
//         .collect();

//     let result = stringify_name_with_title(&name); 
//     println!("{}", result);   

// }


// fn stringify_name_with_title(name: &Vec<String>) -> String {
//     let mut name_clone = name.clone(); // Clone the input vector
//     name_clone.push(String::from("Esq.")); // Add "Esq." to the end
//     let full = name_clone.join(" "); // Join all the words with a space
//     full
// }

// fn main() {
//     // Convert the string into a Vec<String> by splitting into words
//     let name: Vec<String> = "go home"
//         .split_whitespace() // Split string into words
//         .map(String::from) // Convert &str to String
//         .collect(); // Collect into a Vec<String>
    
//     // Pass the vector by reference to the function
//     let result = stringify_name_with_title(&name); 
//     println!("{}", result); // Outputs: "go home Esq."
// }


// fn add_big_strings(dst: &mut Vec<String>, src: &[String]) {
//     let largest: &String = dst.iter().max_by_key(|s| s.len()).unwrap();
//     let to_add: Vec<String> = 
//         src.iter().filter(|s| s.len() > largest.len()).cloned().collect();
//     dst.extend(to_add);
// }


// fn get_first(name: &(String, String)) -> &String {
//     &name.0
// }

// fn main() {
//     let mut name = (
//         String::from("Ferris"), 
//         String::from("Rustacean")
//     );
//     let first = get_first(&name);
//     name.1.push_str(", Esq.");
//     println!("{first} {}", name.1);

// }


// fn main() {
   
//     let mut a = [0, 1, 2, 3];
//     let (a_l, a_r) = a.split_at_mut(2);
//     let x = &mut a_l[1];
//     let y = &a_r[0];
//     *x += *y;

//     }


// fn main() {
//     let mut a = [0, 1, 2, 3];
//     let (a_l, a_r) = a.split_at_mut(2);

//     // First, extract the value immutably
//     let y = a_r[0];  // Immutable borrow is fine here

//     // Now, create the mutable reference
//     let x = &mut a_l[1];  // Mutable borrow is fine after using `y`

//     *x += y;  // Modify the value of `a_l[1]` using the value of `y`

//     println!("{:?}", a);  // Output: [0, 3, 2, 3]
// }


// fn first_word(s: &String) -> usize{
//     // #strings are stored as bytes that's why we are converting it.
//     let bytes = s.as_bytes();  

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return i;
//         }
//     }

//     s.len()
// }



// these are equal
// let s = String::from("hello world");

// let hello = &s[0..5];
// let world = &s[6..11];



// these are equal

// let s = String::from("hello");

// let slice = &s[0..2];
// let slice = &s[..2];


// let s = String::from("hello");

// let len = s.len();

// let slice = &s[3..len];
// let slice = &s[3..];


// fn first_word(s: &String) -> &str {
//     let bytes = s.as_bytes();

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &s[0..i];
//         }
//     }

//     &s[..]
// }


// fn first_word(s: &str) -> &str {}


// fn main() {
//     let my_string = String::from("hello world");

//     // `first_word` works on slices of `String`s, whether partial or whole
//     let word = first_word(&my_string[0..6]);
//     let word = first_word(&my_string[..]);
//     // `first_word` also works on references to `String`s, which are equivalent
//     // to whole slices of `String`s
//     let word = first_word(&my_string);

//     let my_string_literal = "hello world";

//     // `first_word` works on slices of string literals, whether partial or whole
//     let word = first_word(&my_string_literal[0..6]);
//     let word = first_word(&my_string_literal[..]);

//     // Because string literals *are* string slices already,
//     // this works too, without the slice syntax!
//     let word = first_word(my_string_literal);
// }


// A struct, or structure, is a custom data
//  type that lets you package together and name 
//  multiple related values that make up a meaningful group.
//   If you’re familiar with an object-oriented language, 
//   a struct is like an object’s data attributes.
//    In this chapter, we’ll compare and contrast tuples with structs 
//    to build on what you already 
// know and demonstrate when structs are a better way to group data.


// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: u64,
// }


// fn main() {
//     let user1 = User {
//         active: true,
//         username: String::from("someusername123"),
//         email: String::from("someone@example.com"),
//         sign_in_count: 1,
//     };
// }

// fn build_user(email: String, username: String) -> User {
//     User {
//         active: true,
//         username: username,
//         email: email,
//         sign_in_count: 1,
//     }
// }


// fn build_user(email: String, username: String) -> User {
//     User {
//         active: true,
//         username,
//         email,
//         sign_in_count: 1,
//     }
// }


// fn main() {
   

//     let user2 = User {
//         active: user1.active,
//         username: user1.username,
//         email: String::from("another@example.com"),
//         sign_in_count: user1.sign_in_count,
//     };
// }

// Note that the struct update syntax uses = 
// like an assignment; this is because it moves the data, 
// just as we saw in the “Variables and Data Interacting with Move” section.
//  In this example, we can no longer use user1 as a whole after creating user2 
// because the String in the username field of user1 was moved into user2

// fn main() {
//     // --snip--

//     let user2 = User {
//         email: String::from("another@example.com"),
//         ..user1
//     };
// }


// struct Color(i32, i32, i32);
// struct Point(i32, i32, i32);

// fn main() {
//     let black = Color(0, 0, 0);
//     let origin = Point(0, 0, 0);
// }


// You can also define structs that don’t have any fields! 
// These are called unit-like structs because they behave similarly to (), 
// the unit type that we mentioned in “The Tuple Type” section.



// #[derive(Debug)]
// struct Rectangle {
//     width: u32,
//     height: u32,
// }

// fn main() {
//     let rect1 = Rectangle {
//         width: 30,
//         height: 50,
//     };

//     println!("rect1 is {rect1:?}");
// }


// #[derive(Debug)]
// struct Rectangle {
//     width: u32,
//     height: u32,
// }

// // #To define the function within the context of Rectangle, 
// // we start an impl (implementation) block for Rectangle. 
// // Everything within this impl block will be associated with the Rectangle type. 

// impl Rectangle {
//     fn area(&self) -> u32 {
//         self.width * self.height
//     }
// }

// fn main() {
//     let rect1 = Rectangle {
//         width: 30,
//         height: 50,
//     };

//     println!(
//         "The area of the rectangle is {} square pixels.",
//         rect1.area()
//     );
// }


// We chose &self
// here for the same reason we used &Rectangle in the function version: 
// we don’t want to take ownership, and we just want to read the data in the struct,
// not write to it. If we wanted to change the instance that we’ve called the method on as part of what the method does, we’d use &mut self as the first parameter. 
// Having a method that takes ownership of the instance by using just self as the first parameter is rare; 
// this technique is usually used when the method transforms 
// self into something else and you want to prevent the caller from using the original instance after the transformation.


// impl Rectangle {
//     fn area(&self) -> u32 {
//         self.width * self.height
//     }

//     fn can_hold(&self, other: &Rectangle) -> bool {
//         self.width > other.width && self.height > other.height
//     }
// }

// For example, we could choose to provide an associated 
// function named square that would have one dimension parameter 
// and use that as both width and height, thus making it easier to create
// a square Rectangle rather than having to specify the same value twice:
// impl Rectangle {
//     fn square(size: u32) -> Self {
//         Self {
//             width: size,
//             height: size,
//         }
//     }
// }


// enum IpAddrKind {
//     V4,
//     V6,
// }


// let four = IpAddrKind::V4;
// let six = IpAddrKind::V6;


// fn route(ip_kind: IpAddrKind) {}

// route(IpAddrKind::V4);
// route(IpAddrKind::V6);


// fn main() {
//     enum IpAddrKind {
//         V4,
//         V6,
//     }
    
//     struct IpAddr {
//         kind: IpAddrKind,
//         address: String,
//     }
    
//     let home = IpAddr {
//         kind: IpAddrKind::V4,
//         address: String::from("127.0.0.1"),
//     };
    
//     let loopback = IpAddr {
//         kind: IpAddrKind::V6,
//         address: String::from("::1"),
//     };
//     }


// fn main() {    
//     enum IpAddr {
//         V4(String),
//         V6(String),
//     }
    
//     let home = IpAddr::V4(String::from("127.0.0.1"));
    
//     let loopback = IpAddr::V6(String::from("::1"));
//     }


// The problem isn’t really with the concept but with the particular implementation. 
// As such, Rust does not have nulls, but it does have an enum that 
// can encode the concept of a value being present or absent. 
// This enum is Option<T>, and it is defined by the standard library as follows:


// enum Option<T> {
//     None,
//     Some(T),
// }


// struct Result1<T, E> {
//     ok: Option<T>,
//     err: Option<E>,
//   }
//   enum Result2<T, E> {
//     Ok(T),
//     Err(E)
//   }
  

// match is like a dictionary in python


// enum Coin {
//     Penny,
//     Nickel,
//     Dime,
//     Quarter,
// }

// fn value_in_cents(coin: Coin) -> u8 {
//     match coin {
//         Coin::Penny => 1,
//         Coin::Nickel => 5,
//         Coin::Dime => 10,
//         Coin::Quarter => 25,
//     }
// }

// #[derive(Debug)] // So we can print UsState
// enum UsState {
//     Alabama,
//     Alaska,
// }

// enum Coin {
//     Penny,
//     Nickel,
//     Dime,
//     Quarter(UsState),
// }



// fn value_in_cents(coin: Coin) -> u8 {
//     match coin {
//         Coin::Penny => 1,
//         Coin::Nickel => 5,
//         Coin::Dime => 10,
//         Coin::Quarter(state) => {
//             println!("State quarter from {state:?}!");
//             25
//         }
//     }
// }


// fn main(){
//     let coin = value_in_cents(Coin::Quarter(UsState::Alabama));
//     println!("{:?}", coin);
// }


// fn plus_one(x: Option<i32>) -> Option<i32> {
//     match x {
//         None => None,
//         Some(i) => Some(i + 1),
//     }
// }

// let five = Some(5);
// let six = plus_one(five);
// let none = plus_one(None);


// let dice_roll = 9;
// match dice_roll {
//     3 => add_fancy_hat(),
//     7 => remove_fancy_hat(),
//     other => move_player(other),
// }

// fn add_fancy_hat() {}
// fn remove_fancy_hat() {}
// fn move_player(num_spaces: u8) {}



// fn plus_one(x: Option<i32>) -> Option<i32> {
//     match x {
//         None => None
//         Some(i) => Some(i + 1),
//     }
// }


// let config_max = Some(3u8);
// match config_max {
//     Some(max) => println!("The maximum is configured to be {max}"),
//     _ => (),
// }

// fn main() {
//     let config_max = Some(3u8);
//     if let Some(max) = config_max {
//         println!("The maximum is configured to be {max}");
//     }
// }


// let mut count = 0;
// match coin {
//     Coin::Quarter(state) => println!("State quarter from {state:?}!"),
//     _ => count += 1,
// }

// let mut count = 0;
// if let Coin::Quarter(state) = coin {
//     println!("State quarter from {state:?}!");
// } else {
//     count += 1;
// }


// mod front_of_house {
//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//     }
// }

// pub fn eat_at_restaurant() {
//     // Absolute path
//     crate::front_of_house::hosting::add_to_waitlist();

//     // Relative path
//     front_of_house::hosting::add_to_waitlist();
// }


// fn deliver_order() {}

// mod back_of_house {
//     fn fix_incorrect_order() {
//         cook_order();
//         super::deliver_order();
//     }

//     fn cook_order() {}
// }


// Because the toast field in the back_of_house::Breakfast struct is public, in eat_at_restaurant we can write and read to the toast field using dot notation.
//  Notice that we can’t use the seasonal_fruit field in eat_at_restaurant, because seasonal_fruit is private. 
// Try uncommenting the line modifying the seasonal_fruit field value to see what error you get!
// Also, note that because back_of_house::Breakfast has a private field, 
// the struct needs to provide a public associated function that constructs an instance of Breakfast (we’ve named it summer here). 
// If Breakfast didn’t have such a function, 
// we couldn’t create an instance of Breakfast in eat_at_restaurant because we couldn’t set the value of the private seasonal_fruit field in eat_at_restaurant.


// mod back_of_house {
//     pub struct Breakfast {
//         pub toast: String,
//         seasonal_fruit: String,
//     }

//     impl Breakfast {
//         pub fn summer(toast: &str) -> Breakfast {
//             Breakfast {
//                 toast: String::from(toast),
//                 seasonal_fruit: String::from("peaches"),
//             }
//         }
//     }
// }

                
// pub fn eat_at_restaurant() {
//     // Order a breakfast in the summer with Rye toast
//     let mut meal = back_of_house::Breakfast::summer("Rye");
//     // Change our mind about what bread we'd like
//     meal.toast = String::from("Wheat");
//     println!("I'd like {} toast please", meal.toast);

//     // The next line won't compile if we uncomment it; we're not allowed
//     // to see or modify the seasonal fruit that comes with the meal
//     // meal.seasonal_fruit = String::from("blueberries");
// }

// fn main() {
//     eat_at_restaurant();
// }



// mod back_of_house {
//     pub enum Appetizer {
//         Soup,
//         Salad,
//     }
// }

// pub fn eat_at_restaurant() {
//     let order1 = back_of_house::Appetizer::Soup;
//     let order2 = back_of_house::Appetizer::Salad;
// }


// use std::collections::HashMap;

// fn main() {
//     let mut map = HashMap::new();
//     map.insert(1, 2);
// }


// use std::fmt::Result;
// use std::io::Result as IoResult;

// fn function1() -> Result {
   
// }

// fn function2() -> IoResult<()> {
  
// }

// use std::collections::*;

// let v: Vec<i32> = Vec::new();


// let v = vec![1, 2, 3];

// // Updating a Vector
// let mut v = Vec::new();

// v.push(5);
// v.push(6);
// v.push(7);
// v.push(8);


// As with any variable, if we want to be able to change its value,
//  we need to make it mutable using the mut keyword


// fn main(){  
// let v = vec![1, 2];

// let third: Option<&i32> = v.get(2);

// let third: &i32 = &v[2];
// println!("The third element is {third}");

// match third {
//     // what happens is the variable takes on the code assigned 
//     // by the some method 
//     Some(third) => println!("The third element is {third}"),
//     None => println!("There is no third element."),
// }

// }

// fn main(){

// let mut v = vec![1, 2, 3, 4, 5];

// let first = v[0];

// v.push(6);

// println!("The first element is: {first}");


// }

// fn main(){
// let v = vec![100, 32, 57];
// for i in &v {
//     println!("{i}");
// }
// }


// fn main(){
// let mut v = vec![100, 32, 57];
// for i in &mut v {
//     *i += 50;
//     println!("{i}");
// }

// }



/// The above Rust code defines an enum `SpreadsheetCell` with three variants: `Int(i32)`, `Float(f64)`,
/// and `Text(String)`. It then creates a vector `row` containing instances of `SpreadsheetCell` with
/// different values: an integer `3`, a text string "blue", and a floating-point number `10.12`.




// enum SpreadsheetCell {
//     Int(i32),
//     Float(f64),
//     Text(String),
// }



// let row = vec![
//     SpreadsheetCell::Int(3),
//     SpreadsheetCell::Text(String::from("blue")),
//     SpreadsheetCell::Float(10.12),
// ];



// {

//     let v = vec![1, 2, 3, 4];

//     // do stuff with v
// } // <- v goes out of scope and is freed here

//  strings are implemented as a collection of bytes


// fn main(){
// let data = vec![1, 2, 3, 4];

// println!("{}", &data)

// }


// fn main() {
//     let data = vec![1, 2, 3, 4];

//     // Create a copy using `.clone()` and print it
//     let data_copy = data.clone();
//     println!("{:?}", data_copy);
// }


// String::from and to_string do the same thing,
//  so which one you choose is a matter of style and readability


// let hello = "Здравствуйте";
// let answer = &hello[0];




// use std::collections::HashMap;

// let mut scores = HashMap::new();

// scores.insert(String::from("Blue"), 10);
// scores.insert(String::from("Yellow"), 50);


// use std::collections::HashMap;

// let field_name = String::from("Favorite color");
// let field_value = String::from("Blue");

// let mut map = HashMap::new();
// map.insert(field_name, field_value);
// field_name and field_value are invalid at this point, try using them and
// see what compiler error you get!



// use std::collections::HashMap;

// let text = "hello world wonderful world";

// let mut map = HashMap::new();

// for word in text.split_whitespace() {
//     let count = map.entry(word).or_insert(0);
//     *count += 1;
// }

// println!("{map:?}");


use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}
