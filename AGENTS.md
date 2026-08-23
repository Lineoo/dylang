# AGENTS.md

Cargo workspace (virtual manifest) whose only member is the binary crate `dyc` — a hand-written interpreter for "Dylang", a language designed around interpreter-stage metatables (see `examples/basic.dyl`, whose comments are the spec, in Chinese).

## Build & run

```sh
cargo build
cargo run --bin dyc -- examples/basic.dyl   # or any .dyl file; CLI takes exactly one file path
```

No tests, no CI, no README. Verification is `cargo build` plus running the binary. Requires a recent Rust toolchain (edition 2024; let-chains used in `dyc/src/parser.rs`).

## Architecture

Pipeline is wired in `dyc/src/main.rs:29` (`run`): `lexer::Lexer` -> `parser::Parser` -> `eval::Evaluator`. All three stages are hand-written and error via `Result<_, String>`; `main` prints `error: {err}` and exits 1.

- `dyc/src/lexer.rs` — tokenizer; supports only `//` line comments (no block comments).
- `dyc/src/parser.rs` — recursive descent; statements (`let`), postfix calls, int/str/var primaries.
- `dyc/src/eval.rs` — `Value` is Int/Str/Nil; calls always error ("cannot call value").
- `dyc/src/ast.rs` — `Stmt` (Let/Expr) and `Expr` (Int/Str/Var/Call).

The language currently implements only `let`, integer/string literals, variable refs, and calls (which fail at eval). Everything in `examples/basic.dyl` beyond that — metatables, `::` meta-accessor, `@unsafe`, `struct`, `impl`, `assert`, `drop`, ref-tracking — is **unimplemented**; don't treat `examples/basic.dyl` as a passing fixture.

## Gotchas

- `dyc/Cargo.toml` declares `chumsky = "0.13.0"` but the code is a hand-written lexer/parser; `chumsky` is referenced nowhere in `dyc/src`. Don't introduce chumsky-combinator code expecting it to match existing style.
- `print` is not a builtin — a bare call evaluates to "undefined variable `print`".
- Design notes (including new features and intended semantics) live as comments in `examples/basic.dyl`; update it when changing language semantics.
