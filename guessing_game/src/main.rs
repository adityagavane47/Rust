use std::io;

fn main() {
    println!("Lets play the gessing game!!");

    println!("Enter your guess:");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess);

    println!("you guessed {guess}");
}
