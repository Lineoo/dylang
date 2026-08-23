# AGENTS.md

Cargo workspace (virtual manifest) whose only member is the binary crate `dyc` — a hand-written interpreter for "Dylang", a language designed around interpreter-stage metatables (see `examples/example.dyl`, whose comments are the spec, in Chinese).

## Build & run

```sh
cargo build
cargo run --bin dyc -- examples/first_step.dyl   # or any .dyl file; CLI takes exactly one file path
```

No tests, no CI, no README. Verification is `cargo build` plus running the binary. Requires a recent Rust toolchain (edition 2024).

## Architecture

Pipeline is wired in `dyc/src/main.rs` (`run`): `lexical::tokenize` -> `syntax::parse` -> `eval::Evaluator::eval`. All stages are hand-written and error via `Result<_, String>`; `main` prints `error: {err}` and exits 1.

- `dyc/src/token.rs` — `Token` (Ident/Int/Str plus dedicated `Let`/`Impl`/`Semicolon`/`Eq` variants) and `TokenIndex` (`token` + `line`/`column`).
- `dyc/src/lexical.rs` — char-based state-machine lexer. Returns `Result<Vec<TokenIndex>, String>`. Supports `//` line and `/* */` block comments, and string escapes `\n \t \r \\ \"`. Any character outside an identifier/number/string/comment is an error.
- `dyc/src/syntax.rs` — token-state-machine parser over `&[TokenIndex]`. Statements: `let`, `=` assignment, `impl` (metatable attachment).
- `dyc/src/ast.rs` — `Stmt` (Let/Assign/Impl), `Expr` (Int/Str). `Let` carries optional `let_assign` and `let_impl`.
- `dyc/src/eval.rs` — `Value` is Int/Str/Nil; `Env` holds `vars` and `impls` (the variable's meta table).

The language currently implements only `let`, `=` assignment, `impl` (metatable attachment), integer/string literals, and `;`-terminated statements. Everything in `examples/example.dyl` beyond that — metatables via `::`, `@unsafe`, `struct`, `assert`, `drop`, ref-tracking, calls — is **unimplemented**; don't treat `examples/example.dyl` as a passing fixture.

## Gotchas

- Keywords `let` and `impl` are lexed into dedicated `Token` variants; there are no bare-ident keyword checks in the parser.
- `Expr` is only Int/Str — there are no variable references; assignment/impl values must be literals.
- Non-ASCII characters outside strings are a lexer error.
- `print` is not a builtin.
- Design notes (including new features and intended semantics) live as comments in `examples/example.dyl`; update it when changing language semantics.
