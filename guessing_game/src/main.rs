use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
   println!("Guess the Number!"); 

   //Generate a random number between 1 and 100 inclusive
   let secret_number = rand::thread_rng().gen_range(1..=100);
   
   println!("The secret_number is: {secret_number}"); //(We'll keep this visble for testing!) 

   loop {
   println!("Please input your guess.");

   let mut guess = String::new();
    
   io::stdin()
       .read_line(&mut guess)
       .expect("Failed to read line");

   // Convert the guess from a String to a u32 number,  handling invalid inputs  
   let guess: u32 = match guess.trim().parse() {
      Ok(num) => num,
      Err(_) => {
          println!("Please type a number!"); 
          continue;
      }     
   };

   println!("You guessed: {guess}");
   
   // 2nd match: compare u32 against secret_number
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