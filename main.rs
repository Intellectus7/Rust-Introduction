// Rust program for a math quiz game and a standard calculator mode.

use std::io::{self, Write};
use rand::Rng; // Correct import for random number generation
use std::process;
use meval::eval_str; // The meval crate is used for expression evaluation
use std::time::{Duration, Instant};
use std::thread;
use std::sync::mpsc;


fn rand_range(min: i32, max: i32) -> i32 {
    rand::thread_rng().gen_range(min..=max)
}

// A helper function to get string input from the user.
// It handles "exit" commands gracefully.
pub fn get_string(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let trimmed_input = input.trim().to_string();
    if trimmed_input.to_lowercase() == "exit" {
        process::exit(0);
    }
    trimmed_input
}

// This function checks the user's answer within a time limit.
// It uses a channel to communicate between threads and handles the timeout.
// Returns a &'static str indicating the result.
fn check_answer_with_timeout(duration: u64, correct_answer: &str) -> &'static str {
    let (tx, rx) = mpsc::channel();
    let correct_answer_cloned = correct_answer.to_string();
    
    // Spawn a new thread to get user input asynchronously.
    thread::spawn(move || {
        let input = get_string("Enter the result: ");
        let _ = tx.send(input);
    });

    let time_limit = Duration::from_secs(duration);

    // Wait for a message from the input thread or timeout.
    match rx.recv_timeout(time_limit) {
        Ok(user_input) => {
            // Check if the user's input is correct.
            if user_input.trim().to_lowercase() == correct_answer_cloned.trim().to_lowercase() {
                println!("\nCorrect!");
                "Correct"
            } else {
                println!("\nWrong! The correct answer was: {}", correct_answer);
                "Wrong"
            }
        },
        Err(mpsc::RecvTimeoutError::Timeout) => {
            println!("\nTime's up! The correct answer was: {}", correct_answer);
            "Timeout"
        },
        Err(_) => {
            println!("\nError receiving input.");
            "Error"
        }
    }
}

// It converts both strings to lowercase for a proper comparison.
fn word_similarity(prompt: &str, base: &str) -> f32 {
    let prompt_lower = prompt.to_lowercase();
    let base_lower = base.to_lowercase();

    if prompt_lower == base_lower {
        return 1.0;
    }

    let min_length = prompt_lower.len().min(base_lower.len());
    let max_length = prompt_lower.len().max(base_lower.len());
    let mut score = 0;

    for i in 0..min_length {
        if prompt_lower.chars().nth(i) == base_lower.chars().nth(i) {
            score += 1;
        }
    }

    score as f32 / max_length as f32
}

// This function provides a standard calculator-like experience.
// The loop now has an exit condition.
fn standard_mode() {
    println!("--- Standard Mode ---");
    loop {
        let question = get_string("Enter an equation (or 'exit' to quit): ");
        if question.is_empty() {
            continue;
        }

        match eval_str(&question) {
            Ok(value) => println!("Result: {}", value),
            Err(e) => println!("Sorry, I didn't get that. Error: {}", e),
        }
    }
}

// The core logic for the timed math quiz game.
fn game_mode() -> f32 {
    println!("--- Game Mode ---");
    let time_limit_input = get_string("Please enter your time limit (in seconds): ");
    let time_limit = match time_limit_input.parse::<u64>() {
        Ok(t) => t,
        Err(_) => {
            println!("Invalid time limit. Defaulting to 10 seconds.");
            10
        }
    };
    
    let mut score = 0.0;
    let mut total_questions = 0.0;
    
    loop {
        // Generate a random math problem.
        let num1 = rand_range(1, 100);
        let num2 = rand_range(1, 100);
        let operators = ["+", "-", "*", "/"];
        let op = operators[rand_range(0, 3) as usize];
        let equation = format!("{} {} {}", num1, op, num2);

        println!("\nWhat is {}?", equation);

        // Solve the equation internally.
        let correct_answer = match eval_str(&equation) {
            Ok(val) => val.to_string(),
            Err(_) => {
                println!("Error generating equation. Skipping this question.");
                continue;
            }
        };

        // Check the user's answer with the timeout.
        let result = check_answer_with_timeout(time_limit, &correct_answer);
        
        total_questions += 1.0;
        if result == "Correct" {
            score += 1.0;
        }

        let final_result = (score / total_questions) * 100.0;
        println!("Your current score is {:.2}% ({:.0}/{:.0})", final_result, score, total_questions);
    }
}

fn main() {
    println!("Welcome to the Math Game!");
    let user_input = get_string("Do you want Game Mode or Standard Mode (or 'exit' to quit)? ");

    let game_probability = word_similarity("game mode", &user_input);
    let standard_probability = word_similarity("standard mode", &user_input);

    if game_probability >= standard_probability {
        game_mode();
    } else {
        standard_mode();
    }
}
