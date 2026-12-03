---
name: laraoxide
description: >
  Port an existing Laravel PHP app (Laravel 10+) to Laravel Rust and prove
  the port behaves the same. Use when the user wants to migrate, port,
  convert or rewrite a Laravel PHP app, controller, model, Blade view or
  test in Laravel Rust, asks whether their Laravel app can move to Rust,
  or runs /port-audit.
---

# Laravel PHP → Laravel Rust

Preview release: only `/port-audit` is available. Porting commands (`/port-plan`, `/port-next`, `/port-verify`) come later.

## Hard rules

1. Before writing Rust, run `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` in the Rust app and read the docs it points to. Never write Laravel Rust APIs from memory. When a bundled skill and the docs disagree, the docs win (see `references/php-to-rust-traps.md`).
2. The PHP app is read-only. Never write into it.
3. Never invent a mapping. An unknown package or feature stays red until someone verifies it.

## /port-audit

Answers "Will this app port, and how much work is it?" Writes nothing to the PHP app.

1. Install the `laraoxide` CLI once, unless `laraoxide --help` already works (needs Rust 1.85+; Laravel Rust itself needs 1.99+). If this skill folder has a `tool/` directory:
   `cargo install --path <this skill>/tool --locked`
   Otherwise, from the public repo:
   `cargo install --git https://github.com/andre-arc/LaraOxide laraoxide --locked`
2. Inventory the app. `--php` is the command that runs PHP in the app directory (default `php`); routes come from `artisan route:list --json`, so the app's dependencies must be installed:
   `laraoxide audit <php-app> --out inventory.json`
   With Docker instead of local PHP:
   `laraoxide audit <php-app> --php "docker run --rm -v <abs-php-app>:/app -w /app php:8.3-cli php"`
3. Score it and show the report:
   `laraoxide feasibility inventory.json`

Present the report to the user as is: the verdict, the per-section table, then blockers (red) and items that need a human (yellow). For each red package, say it has no verified mapping yet; do not suggest a crate unless the user asks, and then mark it unverified.

If the report notes routes couldn't be listed, tell the user how to fix `--php` and re-run; don't guess routes from the route files.

## What the colours mean

- **Green:** a mapping verified against the Laravel Rust 0.1.4 docs or the spike.
- **Yellow:** portable, but a person must decide or write it by hand (closure routes, custom middleware, unverified rules or Blade directives, runtime-built validation, Sanctum tokens, `Crypt::encrypt` values).
- **Red:** no mapping: Livewire, Filament, Nova, or a package not in `references/packages.md`. Nova is never ported (commercial, closed source): tell the user to keep it in PHP under their own licence.

## References

Mappings verified so far, for planning and for answering questions:
`references/blade-to-jinja.md`, `routing-handlers.md`, `validation.md`, `models-eloquent.md`, `auth-sessions.md`, `packages.md`, `php-to-rust-traps.md`, and `livewire-filament.md` (strategies for red Livewire, Filament and Nova items; explain these when the audit flags them).
