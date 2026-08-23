# AGENTS.md

Cargo workspace (virtual manifest) whose only member is the binary crate `dyc` — a hand-written interpreter for "Dylang", a language designed around interpreter-stage metatables (see `examples/example.dyl`, whose comments are the spec, in Chinese).

## Build & run

```sh
cargo build
cargo run --bin dyc -- examples/first_step.dyl   # or any .dyl file; CLI takes exactly one file path
```

No tests, no CI, no README. Verification is `cargo build` plus running the binary. Requires a recent Rust toolchain (edition 2024).

## Architecture

Pipeline is wired in `dyc/src/main.rs` (`run`): `lexical::tokenize` -> `syntax::parse` -> `eval::Evaluator::eval`. Stages are hand-written. The pipeline is **all debug-only**: after parsing, `run` does `println!("{:?}", program)` — running the binary always prints the AST before evaluating. `main` prints `error: {err}` and exits 1 on a returned `Err`.

- `dyc/src/token.rs` — `Token` (Ident/Int/Str plus dedicated `Let`/`Impl`/`Semicolon`/`Eq` variants) and `TokenIndex` (`token` + `line`/`column`).
- `dyc/src/lexical.rs` — char-based state-machine lexer. Supports `//` line and `/* */` block comments, and string escapes `\n \t \r \\ \"`. Error handling is misleading: the signature returns `Result<Vec<TokenIndex>, String>`, but unexpected characters, unknown escapes, and unterminated strings/comments `panic!` (with `line:column`), they do not return `Err`.
- `dyc/src/syntax.rs` — token-state-machine parser over `&[TokenIndex]`. Statements: `let`, `=` assignment, `impl` (metatable attachment).
- `dyc/src/ast.rs` — `Program { stmts }`, `Stmt` (Let/Assign/Impl), `Expr` (Int/Str). `Let` carries optional `let_assign` and `let_impl`.
- `dyc/src/eval.rs` — `Evaluator` has a single `vars: HashMap<String, HashMap<String, Value>>` (var name -> its meta table); there is no separate `Env`/`impls`. `Value` is Int/Str/Vec/Map/Var/Nil (Vec/Map/Var are `#[expect(unused)]`). `Evaluator::new()` pre-seeds builtin type vars `type`, `i64`, `str`, each with a `type` entry pointing at itself. **`Assign` evaluates to a no-op** and `let_assign` is ignored; only `impl` actually writes to a var's meta table.

The language currently implements only `let`, `=` assignment (parse-only, no-op at eval), `impl` (metatable attachment), integer/string literals, and `;`-terminated statements. `examples/first_step.dyl` is the passing smoke fixture. `examples/example.dyl` (the design spec, comments in Chinese) plus `type_system.dyl`/`interpreter.dyl` use `::`, `@unsafe`, `struct`, `assert`, `drop`, ref-tracking, and calls — all **unimplemented**; they panic at the lexer. Don't treat them as passing fixtures.

## Gotchas

- Keywords `let` and `impl` are lexed into dedicated `Token` variants; there are no bare-ident keyword checks in the parser.
- `Expr` is only Int/Str — there are no variable references; assignment/impl values must be literals.
- Non-ASCII characters outside strings are a lexer panic.
- `print` is not a builtin.
- Design notes (including new features and intended semantics) live as comments in `examples/example.dyl`; update it when changing language semantics.
