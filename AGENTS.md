# AGENTS.md

These are the rules for AI coding agents working in this repo.

## Build and test
- Rust: `cd engine && cargo build && cargo test`
- Java: `cd control-plane && ./gradlew build`

## Conventions
- Rust: run `cargo fmt` and `cargo clippy -- -D warnings` before committing.
- Java: write constructor injection only. Don't use field `@Autowired`.
- Keep changes small and focused, one concern per PR.

## Boundaries
- Never commit secrets or `.env` files.
- Don't edit `LICENSE`.