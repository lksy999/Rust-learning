use std::io::{self, Write};

fn main() {
    // let mut x = 5;
    // println!("x = {}", x);
    // x = 6;
    // println!("x = {}", x);



//// Data types in Rust are divided into two categories: scalar and compound types. Scalar types represent a single value, while compound types can group multiple values into one type. The four primary scalar types in Rust are integers, floating-point numbers, Booleans, and characters.



//integers are whole numbers that can be either signed or unsigned. Signed integers can represent both positive and negative values, while unsigned integers can only represent non-negative values. The size of an integer type is determined by the number of bits it uses to store the value. For example, an i32 is a signed 32-bit integer, while a u64 is an unsigned 64-bit integer.



// Signed integers (i) store negative and positive values, while unsigned integers (u) store only zero and positive values.

//signed int 
let _age: i32 = 22;

//unsigned int

//If you intentionally don't want to use it, prefix its name with _.
// underscore tells Rust that the unused variable is intentional.
let _age: u8 = 255;

//Both i8 and u8 use 8 bits, but their ranges are different.
//Each signed variant can store numbers from −(2n − 1) to 2n − 1 − 1 inclusive, 
//where n is the number of bits that variant uses. 
//So, an i8 can store numbers from −(27) to 27 − 1, which equals −128 to 127.
//Unsigned variants can store numbers from 0 to 2n − 1, so a u8 can store numbers from 0 to 28 − 1, 
//which equals 0 to 255.

//// Integer literals are fixed numeric values written directly in code, 
// such as 10, 25, 0xff, and 0b1010.

//u can also suffix the literal with the type, like 42u32 or 42_i32.

// let x = 100i32;
// let y = 200u32;

//floating-point numbers are numbers that have a decimal point. Rust has two floating-point types: f32 and f64, which represent 32-bit and 64-bit floating-point numbers, respectively. The default type is f64, which provides more precision than f32.


// tuple is a compound type that can group multiple values of different types into a single value. A tuple is defined using parentheses and can contain any number of values, separated by commas. Each value in a tuple can be of a different type, and the values can be accessed using pattern matching or by using dot notation with an index.

// let tup: (i32, f64, u8) = (500, 6.4, 1);

// let (x, y, z) = tup;

// println!("The value of y is: {y}");


//to get an array index from the user:

let a = [1, 2, 3, 4, 5];
print!("Enter your index between [0-4] here: ");
io::stdout().flush().expect("Failed to flush output");

let mut index = String::new();

std::io::stdin()
    .read_line(&mut index)
    .expect("failed to get index");

//Why are both variables named index?

//Rust allows this through a feature called variable shadowing. 
// The new index shadows the previous index.

let index: usize = index.trim().parse().expect("index entered was not a number");

let answer = a[index];

println!("The value of the array at index {index} is: {answer}");



}