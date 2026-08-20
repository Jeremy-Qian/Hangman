use rand::Rng;
use std::io;

const LIVES: u8 = 6;

/// Draws a hangman and returns if player is still alive
fn draw_man(lives_left: u8) -> bool {
    match lives_left {
        6 => {
            println!("  ____");
            println!("  |  |");
            println!("     |");
            println!("     |");
            println!("     |");
            println!("_____|");
        }
        5 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!("     |");
            println!("     |");
            println!("_____|");
        }
        4 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!("  |  |");
            println!("     |");
            println!("_____|");
        }
        3 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!(" /|  |");
            println!("     |");
            println!("_____|");
        }
        2 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!(r" /|\ |");
            println!("     |");
            println!("_____|");
        }
        1 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!(r" /|\ |");
            println!(" /   |");
            println!("_____|");
        }
        0 => {
            println!("  ____");
            println!("  |  |");
            println!("  O  |");
            println!(r" /|\ |");
            println!(r" / \ |");
            println!("_____|");
            return false;
        }
        _ => {
            println!("Invalid number of lives.");
            return false;
        }
    }
    true
}

fn main() {
    let words: Vec<&str> = vec![
        "torture",
        "davidland",
        "jonathanland",
        "flag",
        "ramp",
        "baoan",
        "rampion",
        "rampage",
        "bushes",
        "bear",
        "lamppost",
        "rampact",
        "injury",
        "venus johntrap",
    ];
    let secret_word = words[rand::thread_rng().gen_range(0..words.len())];
    let characters: Vec<char> = secret_word.chars().collect::<Vec<char>>();
    let mut wrong_guesses: Vec<char> = vec![];
    let mut lives = LIVES;
    println!("---HANGMAN---");
    draw_man(LIVES);
    println!("Current Word:");
    println!("{}", "_".repeat(secret_word.len()));
    let mut guessed: Vec<char> = Vec::new();
    loop {
        println!("Enter a letter:");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guessed_char = guess.chars().next().unwrap();
        guessed.push(guessed_char);

        let display: String = characters
            .iter()
            .map(|c| if guessed.contains(c) { *c } else { '_' })
            .collect();

        if !characters.contains(&guessed_char) {
            lives -= 1;
            wrong_guesses.push(guessed_char);
        }

        println!("Current Word:");
        println!("{}", display);
        println!("Missed Words:");
        if wrong_guesses.len() != 0 {
            for wrong in &wrong_guesses {
                print!("{} ", wrong);
            }
            println!("");
        } else {
            println!("None")
        }

        if !draw_man(lives) {
            println!("\nYou lost. The word was: {}", secret_word);
            break;
        }

        if !display.contains('_') {
            println!("You won! The word was: {}", secret_word);
            break;
        }
    }
}

#[cfg(test)]
#[test]
fn it_works() {
    assert_eq!(1 + 1, 2);
}
