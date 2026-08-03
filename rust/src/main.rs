use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Guess a number!");

    let mut rng = rand::thread_rng();
    let random_num = rng.gen_range(1..100);

    loop {
        println!("Enter your guess.");

        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("failed to read_line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_)  => continue,
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&random_num) {
            Ordering::Less => println!("Too short!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
            
        }
   }
}


