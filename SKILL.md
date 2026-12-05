---
name: larakiln
description: >
  Port an existing Laravel PHP app (Laravel 10+) to Laravel Rust and prove
  the port behaves the same. Use when the user wants to migrate, port,
  convert or rewrite a Laravel PHP app, controller, model, Blade view or
  test in Laravel Rust, asks whether their Laravel app can move to Rust,
  or runs /port-audit, /port-plan, /port-next or /port-verify.
---

# Laravel PHP → Laravel Rust

Preview release: `/port-audit`, `/port-plan`, `/port-next` and `/port-verify` (route parity) are available. Behaviour checks beyond the ported tests (HTTP diff) come later.

## Hard rules

1. Before writing Rust, run `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` in the Rust app and read the docs it points to. Never write Laravel Rust APIs from memory. When a bundled skill and the docs disagree, the docs win (see `references/php-to-rust-traps.md`).
2. The PHP app is read-only. Never write into it.
3. Never invent a mapping. An unknown package or feature stays red until someone verifies it.
4. One `PORTING.md` item at a time, in order. Don't start the next item while the current one fails to build.
5. Port behaviour, not syntax: same status codes, redirects, validation rules and messages, and auth as the PHP code. Never drop `Authenticate`, a policy check or a validation rule to make something compile.
6. Tick an item only when `cargo build` passes, the item has no `PORT-TODO` left, and its ported tests pass. Never weaken or delete a test to make it pass.

## /port-audit

Answers "Will this app port, and how much work is it?" Writes nothing to the PHP app.

1. Install the `larakiln` CLI once, unless `larakiln --help` already works (needs Rust 1.85+; Laravel Rust itself needs 1.99+):
   `cargo install larakiln --locked`
   If this skill folder has a `tool/` directory (a clone of the repo), `cargo install --path <this skill>/tool --locked` installs that exact version instead.
2. Inventory the app. `--php` is the command that runs PHP in the app directory (default `php`); routes come from `artisan route:list --json`, so the app's dependencies must be installed:
   `larakiln audit <php-app> --out inventory.json`
   With Docker instead of local PHP:
   `larakiln audit <php-app> --php "docker run --rm -v <abs-php-app>:/app -w /app php:8.3-cli php"`
3. Score it and show the report:
   `larakiln feasibility inventory.json`

Present the report to the user as is: the verdict, the per-section table, then blockers (red) and items that need a human (yellow). For each red package, say it has no verified mapping yet and where the app uses it (the report lists the files, when `vendor/` is installed), so the user can judge it as one feature to port, keep in PHP or drop; do not suggest a crate unless the user asks, and then mark it unverified and check its crates.io owners first (`references/packages.md`).

If the report notes routes couldn't be listed, tell the user how to fix `--php` and re-run; don't guess routes from the route files.

## /port-plan

Answers "In what order do we port it?" Run after `/port-audit`.

1. `larakiln manifest inventory.json --out PORTING.md` (next to `inventory.json`, never inside the PHP app). It re-scores the inventory and writes the checklist in dependency order: data and packages, models and policies, input structs, views, routes grouped by controller, background work, tests. Red items go to a separate **Blocked** list and aren't part of the plan.
2. Show the user the progress line, the phase headings with item counts, and the Blocked list. For each blocked item, explain the options from `references/livewire-filament.md` or `references/packages.md`; the user decides.
3. Commit `PORTING.md` to the Rust app's repo. It's the shared state between sessions: tick an item (`- [x]`) only when its Rust code compiles and its ported tests pass. Re-running `larakiln manifest` after a new audit keeps every tick.
4. Once the user has a Rust app (`laravel new <name> --rust`), run `larakiln codegen inventory.json --rust <rust-app>`. It writes models (columns from the PHP migrations, casts, relations), policies, Rust migrations for the test database, input structs, handler stubs (with each PHP `authorize` call as a `PORT-TODO`), the route file (with `auth`, `guest` and `verified` groups), and Blade → Jinja views with Blade components as Jinja macros, and never overwrites an existing file. Follow the wiring steps in `<rust-app>/larakiln-codegen.md`, then `cargo build`. Every guess is marked `PORT-TODO`; resolve those while working through `PORTING.md`, not all at once.

## /port-next

Answers "What do I port now, and where?" Repeat it until `PORTING.md` is done.

1. `larakiln next PORTING.md --inventory inventory.json --rust <rust-app>`. It prints the first unticked item, its PHP source (file and method), the stub `larakiln codegen` wrote for it with its `PORT-TODO` lines, the reference file to read, and when it's done.
2. If the item says **needs a human**, explain the choice to the user and let them decide before writing code.
3. Read the PHP source and the reference, then the framework docs for that topic (hard rule 1). Fill in the stub, or write the item by hand if nothing was generated. Remove each `PORT-TODO` as you resolve it.
4. `cargo build`. If the item has a PHP test, port it as `#[laravel::test]` and run it. Fix until both pass (hard rules 5 and 6).
5. Tick the item in `PORTING.md`, tell the user what changed in one or two lines, and stop. Run the next item only when asked, or when the user asked to port several.

After the last item of a controller, run `/port-verify`.

## /port-verify

Answers "Does the Rust app answer every URL the PHP app does?" Run it after each ported controller and before cutover.

1. `larakiln route-parity inventory.json --rust <rust-app>`. It runs `cargo run -q -- route:list --json` in the Rust app (`--rust-cmd laravel` if the Laravel CLI is installed) and compares method + URI (parameter names may differ) with the PHP routes in the inventory.
2. Pass `--ignore <prefix>` for each path the user decided to keep in PHP (for example `--ignore /admin --ignore /livewire`). Blocked routes, `/up` (built in) and framework routes such as `/storage/{path}` are skipped automatically and listed with the reason.
3. Exit code 1 means routes are missing or there's an **auth gap**: a route behind `auth` in PHP has no `Authenticate` middleware in Rust, or one behind `verified` has no `RequireVerifiedEmail`. Treat an auth gap as a security bug and fix it before anything else.

Route parity proves the URLs exist, not that they behave the same; the ported tests do that.

After the port, upgrading `laravel-rust` itself is not LaraKiln's job: Laravel ships an `upgrading-laravel-rust` agent skill (`.agents/skills/` in new apps) that follows the crate's `docs/upgrade.md`. Point the user to it.

## What the colours mean

- **Green:** a mapping verified against the Laravel Rust docs (0.1.4–0.2.0) or the spike.
- **Yellow:** portable, but a person must decide or write it by hand (closure routes, custom middleware, unverified rules or Blade directives, runtime-built validation, Sanctum tokens, `Crypt::encrypt` values).
- **Red:** no mapping: Livewire, Filament, Nova, or a package not in `references/packages.md`. Nova is never ported (commercial, closed source): tell the user to keep it in PHP under their own licence.

## References

Mappings verified so far, for planning and for answering questions:
`references/blade-to-jinja.md`, `routing-handlers.md`, `validation.md`, `models-eloquent.md`, `auth-sessions.md`, `inertia.md`, `queues-mail-events.md`, `config-env.md` (env vars, Cargo features, custom middleware), `packages.md`, `php-to-rust-traps.md`, and `livewire-filament.md` (strategies for red Livewire, Filament and Nova items; explain these when the audit flags them).
