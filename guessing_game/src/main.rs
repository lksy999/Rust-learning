//Here’s how it works: The program will generate a random integer between 1 and 100. 
//  It will then prompt the player to enter a guess. 
// After a guess is entered, the program will indicate whether the guess is too low or too high. 
// If the guess is correct, the game will print a congratulatory message and exit.
use std::io;
use rand::prelude::*;
use std::cmp::Ordering;

fn main(){
    println!("guess the number between 1 and 100");
    

    let secret_number = rand::rng().random_range(1..=100);

    loop{

    println!("Please input your guess.");
    let mut guess = String::new();
// read_line() takes input as a String; parse() converts it into a number for mathematical operations.

//The trim() method is used to remove any whitespace from the beginning and end of the input string.
//parse() is used to convert the input string into a number. If the input cannot be converted into a number, the program will panic and display the message "Please enter a number".
//The expect() method is used to handle any errors that may occur during the parsing process. If an error occurs, the program will panic and display the message "Please enter a number".
//u32 is a data type that represents an unsigned 32-bit integer. It can hold values from 0 to 4,294,967,295. In this case, it is used to store the user's guess as a number.
//let guess: u32 = guess.trim().parse().expect("Please enter a number");

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
    println!("The secret number was: {secret_number}");

    
        let guess: u32 = guess.trim().parse().expect("please enter a number!");

        //snip
        match guess.cmp(&secret_number){
            Ordering::Less => println!("too small!"),
            Ordering::Greater => println!("too big!"),
            Ordering::Equal => {println!("congratulations!, you guessed the number!");
            break;}
        }        
    }

}