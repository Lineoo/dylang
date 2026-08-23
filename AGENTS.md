# AGENTS.md

Cargo workspace (virtual manifest) whose only member is the binary crate `dyc` — a hand-written interpreter for "Dylang", a language designed around interpreter-stage metatables (see `examples/example.dyl`, whose comments are the spec, in Chinese).

## Build & run

```sh
cargo build
cargo run --bin dyc -- examples/first_step.dyl   # or any .dyl file; CLI takes exactly one file path
```

No tests, no CI, no README. Verification is `cargo build` plus running the binary. Requires a recent Rust toolchain (edition 2024).

## Architecture

Pipeline is wired in `dyc/src/main.rs` (`run`): `lexical::tokenize` -> `syntax::parse` -> `eval::Evaluator::eval`. Stages are hand-written. `main` prints `error: {err}` and exits 1 on a returned `Err`.

- `dyc/src/token.rs` — `Token` (Ident/Int/Str plus dedicated `Let`/`Impl`/`Semicolon`/`Eq` variants) and `TokenIndex` (`token` + `line`/`column`).
- `dyc/src/lexical.rs` — char-based state-machine lexer. Supports `//` line and `/* */` block comments, string escapes `\n \t \r \\ \"`, and nested `(...)`/`<...>` blocks. Error handling is misleading: the signature returns `Result<Vec<TokenIndex>, String>`, but unexpected characters, unknown escapes, and unterminated strings/comments `panic!` (with `line:column`), they do not return `Err`.
- `dyc/src/syntax.rs` — token-state-machine parser over `&[TokenIndex]`. Statements: `let`, `=` assignment, `impl` (metatable attachment). `parse_meta` handles plain (`<X::Y>`) and nested (`<<X::Y>::Z::type>`) meta paths; `parse_args`/`parse_explicit_access` handle `<X::Y>::Z` in call arguments.
- `dyc/src/ast.rs` — `Program { stmts }`, `Stmt` (Let/Assign/Impl/Call/Eval), `Expr` (Int/Str/Var/MetaAccess/ExplicitAccess). `Let` carries optional `let_assign` and `let_impl`.
- `dyc/src/eval.rs` — `Evaluator` has a single `vars: HashMap<String, HashMap<String, Value>>` (var name -> its meta table); there is no separate `Env`/`impls`. `Value` is Int/Str/Vec/Map/Var/Nil (Vec is `#[expect(unused)]`). `Evaluator::new()` pre-seeds builtin type vars `type`, `i64`, `str`, each with a `type` entry pointing at itself. `impl` writes a value under its type key. **`=` assignment** (`let_assign` and standalone `Assign`) stores the value under its type key AND auto-implements the concrete `TypedVariable` meta table directly in the var's table: `vars["<var>"]["TypedVariable"]` = `Value::Map({ type: Var(<type-name>) })`. `ExplicitAccess` (`<X::Y>::Z` / `<<X::Y>::Z::type>`) evaluates the base then calls `lookup_member`, which dispatches on the resolved value type: `Map` -> key lookup; `Var` -> implicit meta-table jump into `vars[name]` (implemented); `Vec` -> index stub (not implemented); other values error.

The language currently implements only `let`, `=` assignment (stores value + auto-impls `TypedVariable`), `impl` (metatable attachment), integer/string literals, meta fetch `<X::Y>`, explicit access `<X::Y>::Z` and nested `<<X::Y>::Z::type>`, `X(args)` calls (no-op) and `X::(args)` evals (`println::` prints), and `;`-terminated statements. `examples/first_step.dyl` is the passing smoke fixture. `examples/example.dyl` (the design spec, comments in Chinese) plus `type_system.dyl`/`interpreter.dyl` use `::`, `@unsafe`, `struct`, `assert`, `drop`, ref-tracking — all **unimplemented**. `interpreter.dyl` parses and evaluates fully (its last two lines print `Var("i64") Var("i64")` and `Var("type") Var("type")`). Don't treat them as passing fixtures.

## Gotchas

- Keywords `let` and `impl` are lexed into dedicated `Token` variants; there are no bare-ident keyword checks in the parser.
- `Expr` has no binary operators; assignment/impl values and call args are limited to literals, variable references, and meta/explicit-access expressions.
- Non-ASCII characters outside strings are a lexer panic.
- `print` is not a builtin.
- Design notes (including new features and intended semantics) live as comments in `examples/example.dyl`; update it when changing language semantics.
