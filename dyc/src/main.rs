mod ast;
mod eval;
mod lexical;
mod syntax;
mod token;

use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: dyc <file>");
        process::exit(1);
    }

    let src = match fs::read_to_string(&args[1]) {
        Ok(src) => src,
        Err(err) => {
            eprintln!("error: failed to read {}: {err}", args[1]);
            process::exit(1);
        }
    };

    run(&src);
}

fn run(src: &str) -> () {
    let mut errors = Vec::new();

    let tokens = lexical::tokenize(src, &mut errors);

    if !errors.is_empty() {
        println!("{tokens:?}\n");
        println!("tokenizer error:");
        for error in &errors {
            println!("{error}");
        }
        process::exit(1);
    }

    let program = syntax::parse_block(tokens, &mut errors);

    if !errors.is_empty() {
        println!("{program:?}\n");
        println!("syntax error:");
        for error in &errors {
            println!("{error}");
        }
        process::exit(1);
    }

    let mut evaluator = eval::Evaluator::new();
    match evaluator.eval(&program) {
        Ok(_) => (),
        Err(err) => {
            println!("Program panicked in evaluation:\n{err}");
        }
    };
}
