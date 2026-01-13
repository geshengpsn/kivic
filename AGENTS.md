# Repository Guidelines

## Project Structure & Module Organization
This crate follows the standard Cargo layout: `Cargo.toml` tracks dependencies and metadata, `src/lib.rs` exposes the public API, and additional modules belong in `src/` as `mod_name.rs` (or under `src/mod_name/`). Shared fixtures or mock data can live beside the code under `src/fixtures/`, while end-to-end or binary entry points belong in `src/bin/`. Keep inline unit tests near the code they exercise with `#[cfg(test)]`, and move larger suites into `tests/` so `cargo test` discovers them automatically.

## Build, Test, and Development Commands
- `cargo check` – fast type-check before committing.
- `cargo test` – runs unit and integration tests; add `-- --nocapture` when debugging test output.
- `cargo fmt` – formats the workspace; enforce with `cargo fmt -- --check` in CI.
- `cargo clippy --all-targets --all-features` – lint for Rust 2024 idioms and robotics-specific safety issues.
- `cargo doc --no-deps` – builds API docs to validate public surface changes.

## Coding Style & Naming Conventions
Use Rust 2024 defaults: 4-space indentation, `snake_case` for modules/functions, `CamelCase` for types, and `SCREAMING_SNAKE_CASE` for constants. Document new public functions with `///` comments summarizing hardware behavior or algorithmic guarantees. Prefer immutable bindings and propagate errors with `Result` rather than `unwrap` in robotics control paths. Always run `cargo fmt` and `cargo clippy` before pushing.

## Testing Guidelines
Structure tests to mirror modules: `mod tests` inside each file for unit coverage, plus dedicated integration tests in `tests/` named after the feature under test (e.g., `tests/motor_control.rs`). Favor descriptive `#[test] fn calibrates_pid_gains()` names over numeric IDs. Aim to cover every public function and critical safety branch; when mocking hardware, isolate interfaces via traits so they can be swapped with `#[cfg(test)]` shims. Run `cargo test --features simulation` if a feature-gated sim layer is added.

## Commit & Pull Request Guidelines
The history is empty, so adopt Conventional Commits (`feat`, `fix`, `chore`, etc.) with short <=72 character summaries, optional scope (e.g., `feat(control): add pid tuning`). Describe motivation and testing in the body. Pull requests must include: linked issue or spec, overview of architecture changes, test evidence (commands + results), and screenshots/log excerpts when applicable. Request review before merging and ensure CI (fmt, clippy, test) passes.
