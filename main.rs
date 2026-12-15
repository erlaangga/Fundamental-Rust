use crate::garden::vegetables::Asparagus;
pub mod garden;

use std::collections::HashMap;
use std::io;
use std::fs::File;
use std::io::ErrorKind;
use std::fmt::Display;



struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
    // username: &str, // will return error of no ownership pointer
}

struct Color(i32, i32, i32);

struct Point<T> {
    x: T,
    y: T,
}
struct PointMulti<T, U> {
    x: T,
    y: U,
}

#[derive(Debug)] // outer attribute to implement std::format::display out of the box
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    fn has_width(&self) -> bool {
        self.width > 0
    }
    
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    
pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String { // feels like decorator on python
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

fn main() {
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;
    
    let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];
    
    
    println!("{sum}");
    println!("{difference}");
    println!("{product}");
    println!("{quotient}");
    println!("{truncated}");
    println!("{remainder}");
    // println!("{tup}"); // ngga bisa print
    println!("The value of y is: {y}, x is {x}, and z is {z}");
    println!("The value of six_point_four is: {six_point_four}, five_hundred is {five_hundred}, and one is {one}");
    let the_month = months[1];
    println!("Month is {the_month}");
    
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
    another_function(9);
    print_labeled_measurement(5, 'h');
    
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
    
    let the_plus = plus_one(5);

    println!("The value of the_plus is: {the_plus}");
    
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
    
    
    let next_number = if number > 5 { 5 } else { 6 };
    println!("The value of number is: {next_number}");
    
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
    
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
    
    let mut number = 3;
    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
    
    let a = [3; 5]; // assign default value for array
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }
    
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
    
    let s1 = String::from("hello");
    let s1_len = calculate_length2(&s1); // sent by referencing pointer wont move address label
    println!("The length of '{s1}' is {s1_len}.");
    
    let mut s = String::from("hello");

    // let r1 = &mut s;
    // let r2 = &mut s; // cannot referencing mutable with multiple variable
    // let r2 = &s; // cannot borrow as immutable if others use it mutable
    let r1 = &s; // no problem
    let r2 = &s; // no problem

    println!("{r1}, {r2}");
    
    let r3 = &mut s; // no problem
    println!("{r3}");
    
    // let reference_to_nothing = dangle(); // dangling = reference nothing
    let mut s = String::from("hello world");

    let word = first_word_length(&s);
    println!("{s} first world is {word} words.");
    s.clear();
    println!("{s} first world after clearing is {word} words.");
    
    let s = String::from("hello world");
    let s_len = s.len();
    let hello = &s[0..5];
    let world = &s[6..s_len];
    println!("checking variable of len: {len}");
    println!("{hello} {world}.");
    let all_word = &s[..];
    println!("I say {all_word}.");
    println!("of {s}.");
    
    // structured data
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    
    user1.email = String::from("anotheremail@example.com");
    // let username = user1.username; // will move reference to user1.username to new variable name
    // println!("{username}");
    
    let user2 = build_user(String::from("someone2@example.com"), String::from("someone2"));
    let user3 = User {
        email: String::from("someone3@example.com"),
        ..user1 // will copy value from this object
    };
    
    let black = Color(0, 0, 0);
    
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {rect1:?}");
    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
    
    if rect1.has_width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }
    
    let sq = Rectangle::square(29);
    println!("This box is {sq:?}.");
    println!("This box is {sq:#?}."); // more f
    
    
    println!("Can rect1 hold sq? {:#?}", rect1.can_hold(&sq));
    let coing = Coin::Dime;
    let coing_cent = value_in_cents(&coing);
    println!("{coing:#?} = {coing_cent}");
    
    let coin_alabama = Coin::Quarter(UsState::Alabama);
    let coing_cent = value_in_cents(&coin_alabama);
    println!("{coin_alabama:#?} = {coing_cent}");
    
    let five = Some(5);
    let six = plus_some_one(five);
    let none = plus_some_one(None);
    
    let plant = Asparagus {};
    println!("I'm growing {plant:?}!");
    println!("Why stop in growing asparagus?");
    
    let mut map = HashMap::new();
    map.insert(1, 2);
    
    let v = vec![1, 2, 3, 4, 5];

    let does_not_exist = &v[100];
    let does_not_exist = v.get(100);
    
    let mut v = vec![1, 2, 3, 4, 5];
    let first = &v[0];
    // v.push(6);
    println!("The first element is: {first}");
    
    for i in &v {
        println!("{i}");
    }
    
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    
    println!("Why sto in growing asparagus?");
    let greeting_file_result = File::open("hello.txt");
    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };
    
    let greeting_file = File::open("helo.txt").unwrap(); // unwrap will call Ok or Err directly
    
    let number_list = vec![102, 34, 6000, 89, 54, 2, 43, 8];

    let result = largest(&number_list);
    println!("The largest number is {result}");
    
    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest_char(&char_list);
    println!("The largest char is {result}");
    
    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.0, y: 4.0 };
    let integer_and_float = PointMulti { x: 5, y: 4.0 };
    
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best \
             hockey team in the NHL.",
        ),
    };

    println!("New article available! {}", article.summarize());
    let s = 3.to_string();
    println!("{s}");
    
    let r;

    {
        let x = 5;
        // r = &x; // causing error because of 'dangling'
        r = x;
    }

    println!("r: {r}");
    
    let s: &'static str = "I have a static lifetime.";
    println!("s: {s}");
}

fn another_function(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn plus_one(x: i32) -> i32 {
    x + 1 // without semicolon will return the value
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() returns the length of a String

    (s, length)
}

fn calculate_length2(s: &String) -> usize {
    s.len()
}

// fn dangle() -> &String {
//     let s = String::from("hello");

//     &s
// }

fn first_word_length(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn plus_some_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn largest(list: &[i32]) -> &i32 {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}
