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

    if let Err(err) = run(&src) {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

fn run(src: &str) -> Result<(), String> {
    let tokens = lexical::tokenize(src)?;
    let program = syntax::parse(&tokens)?;

    println!("{:?}", program);

    let mut evaluator = eval::Evaluator::new();
    evaluator.eval(&program)?;
    Ok(())
}
