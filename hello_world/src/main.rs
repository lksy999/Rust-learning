use std::io;

fn main() {
    println!("Welcome to the Rust greeting app!");
    println!("What is your name?");

    let mut name = String::new();//it is used to create a new empty string variable called name
    io::stdin()//it is used for taking input from the user
        .read_line(&mut name)//it is used to read the input from the user and store it in the variable name
        .expect("Failed to read your name");//it is used to handle any errors that may occur while reading the input

    let name = name.trim(); // Remove any leading/trailing whitespace

    if name.is_empty() {
        println!("Hello, mystery person!");
    } else {
        println!("Hello, {name}! Nice to meet you.");
    }
}