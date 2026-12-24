use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number: u32 = gen_rand_num();
    println!("Guess the number!");
    loop {
        println!("Please input your guess:");
        // in rust, variables are immutable by default
        // to make a variable mutable we add `mut`
        // before the variable name
        let mut guess: String = String::new();
        // if we hadn't imported the std::io we could do this:
        // std::io::stdin and then the read_line
        io::stdin()
            // this calls the read_line method on the standard input handle
            // the & means this is a reference
            // like variables, references are immutable by default
            // that's why we need `&mut <variable>`
            .read_line(&mut guess)
            // read_line returns Result<usize, Error>
            // Result is an enumeration (enum)
            // Result's variants are `Ok` and `Err`
            // An instance of Result has an `expect` method
            .expect("Failed to read line");
        // this approach gets the \n from the "Enter" keyboard input
        // in C this is mitigated by using %*c in scanf

        // string parsing
        // this parser is awesome
        // it reads the `: u32` from the variable declaration
        // and parses the string to that number
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // the curly brackets are a `placeholder`
        // we can either put {<variable>} or ("{}", <variable>)
        println!("You guessed: {guess}");

        // compare two varibales with same type
        // This is more than just comparing
        // match expressions will be like match <rtrn> {<cases>}
        // then the rtrn function will return one of the cases
        // making the expression MATCH the case and execute the function
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}

fn gen_rand_num() -> u32 {
    rand::rng().random_range(1..=100)
}
