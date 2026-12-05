# Contributing to LaraKiln

Bug reports, mapping requests and pull requests are all welcome. Open an issue with one of the forms; for a small fix, a pull request alone is fine.

## The one rule: never guess a mapping

Every PHP → Laravel Rust mapping in `references/` and `tool/src/` must be verified, either against the docs shipped with the `laravel-rust` crate (`~/.cargo/registry/src/*/laravel-rust-*/docs`) or by code that compiles and passes a test in a Laravel Rust app. Unverified packages stay red. Say in the PR how you verified it, and add the row to both the reference file and the code (for packages: `references/packages.md` and `tool/src/feasibility.rs`).

## Build and test

```sh
cd tool
cargo +stable clippy --all-targets -- -D warnings
cargo +stable test
```

CI runs the same two commands on every push and pull request.

## Where things live

- `SKILL.md`: the agent workflow (`/port-plan`, `/port-next`, `/port-verify`) and hard rules
- `references/`: verified mappings, one file per area, plus `php-to-rust-traps.md`
- `tool/src/`: the CLI; one file per command (`audit.rs`, `feasibility.rs`, `codegen.rs`, `manifest.rs`, `next.rs`, `route_parity.rs`)

## Test apps

Fixes are checked against public Laravel apps. Only use apps whose licence allows it, and never commit an app's code or a port of an unlicensed app to this repo. Reduce what you need to a small snippet in a test.

## Privacy

Don't paste private application code, `.env` values, `APP_KEY`s or database dumps into issues or pull requests.

## Licence

By contributing you agree that your contribution is released under the MIT licence of this repo.
