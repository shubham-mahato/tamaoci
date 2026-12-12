# tamaoCI

tamaoCI runs several AI coding agents in parallel on one repository without them colliding. Each agent works in its own isolated sandbox (a git worktree plus a container) and gets targeted code context from an AST index. Its changes must pass deterministic verification gates before a pull request is opened.

Status: early development. Licensed under MIT.

## Layout
- `engine/` holds the Rust sandbox, index and CLI.
- `control-plane/` holds the Spring Boot orchestration service.
- `bench/` holds the benchmark tasks and evals.
- `docs/` holds the design notes.