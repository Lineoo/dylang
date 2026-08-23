mod ast;
mod eval;
mod lexer;
mod parser;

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

    if let Err(err) = run(&src) {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

fn run(src: &str) -> Result<(), String> {
    let tokens = lexer::Lexer::new(src).tokenize()?;

    let mut parser = parser::Parser::new(tokens);
    let program = parser.parse()?;

    let mut evaluator = eval::Evaluator::new();
    evaluator.eval(&program)?;
    Ok(())
}
