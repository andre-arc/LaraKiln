# Composer packages → Laravel Rust

`larakiln feasibility` uses this table (kept in sync with `tool/src/feasibility.rs`). A package that isn't listed is **red**: hard rule 3 forbids guessing a mapping. To add one, verify it against the on-disk docs or a spike, then add a row here and in the code.

| Package | Status | Rust side |
| --- | --- | --- |
| `laravel/framework` | green | The framework |
| `laravel/tinker` | green | Not needed |
| `inertiajs/inertia-laravel` | green | Built-in Inertia (React, Vue, Svelte, SSR) |
| `laravel/breeze`, `laravel/fortify` | green | Built-in login, registration, verification, password reset |
| `laravel/socialite` | green | Built-in social login (`social-login.md`) |
| `laravel/scout` | green | Built-in search (`search.md`) |
| `laravel/reverb` | green | `reverb` feature (`websockets.md`) |
| `laravel/pennant` | green | Built-in feature flags (`feature-flags.md`) |
| `guzzlehttp/guzzle` | green | Built-in HTTP client (`http-client.md`) |
| `fakerphp/faker` | green | Faker in model factories (`factories.md`) |
| `predis/predis` | green | `redis` feature |
| `league/flysystem-aws-s3-v3` | green | `s3` feature |
| `resend/resend-laravel` | green | Resend mailer (`RESEND_API_KEY`) |
| `spatie/laravel-permission` | green | Official crate `spatie-laravel-permission` (Spatie). Reuses PHP's five tables as-is (don't re-run the create migration); put `#[model(table = "users", morph = "App\\Models\\User")]` on the account model so `model_type` matches PHP; register `service_provider::<User, Role>()`; `use spatie_permission::HasRoles` gives `assign_role`, `has_role`, `has_permission_to`, `give_permission_to`. PHP caches permissions: set `PERMISSION_PHP_CACHE_STORE` or call `forgetCachedPermissions()` after Rust writes (verified: PHP 6.25 ↔ crate 0.1.3 on laravel-rust 0.2.0, MariaDB, grants read and written both ways) |
| Other `spatie/laravel-*` with an official crate (list below) | yellow | Official crate `spatie-laravel-*` exists; LaraKiln hasn't verified it. Read its README's PHP section first (medialibrary, for one, shares PHP v11's media table via `use_php_media_model`) |
| `laravel/sanctum` | yellow | No built-in API tokens; Sanctum-compatible guard in `auth-sessions.md` keeps existing tokens |
| `tightenco/ziggy` | yellow | Frontend `route()` names become handler paths |
| `laravel/chisel` | green | Install-time tool that strips starter-kit features; not used at runtime |
| `laravel/wayfinder` | yellow | Generated TypeScript route helpers (`@laravel/vite-plugin-wayfinder`); regenerate from the Rust routes or hard-code the URLs |
| `livewire/livewire`, `livewire/volt`, `filament/*` | red | PHP-only UI stacks; see `livewire-filament.md` (keep in PHP, or rewrite in Inertia or Jinja) |
| `laravel/nova` | red | Not supported (commercial, closed source): keep it in PHP under your own licence |
| Any `require-dev` package | green | Dev-only, not shipped |

## Spatie's official crates (checked Dec 5, 2026)

All owned on crates.io by `freekmurze` (some also by the `github:spatie:crates` team), repos `github.com/spatie/laravel-<name>-rust`, depending on `laravel-rust >=0.1, <1.0`: activitylog, analytics, backup, csp, feed, health, honeypot, mailcoach-mailer, mailcoach-sdk, markdown, medialibrary, missing-page-redirector, newsletter, og-image, package-tools, pdf, permission, query-builder, responsecache, schedule-monitor, site-search, sitemap, slack-alerts, sluggable, stripe-webhooks, suspicious-login, tags, translatable, webhook-client, webhook-server.

**Check the owner before mapping any crate.** crates.io already has dozens of unofficial `laravel-*` crates named after PHP packages (`laravel-permission`, `laravel-sanctum`, `laravel-pdf`, …) that aren't from those packages' authors. Look up `https://crates.io/api/v1/crates/<name>/owners`; map only to the package's own vendor (Spatie → `spatie-laravel-*`, owner `freekmurze`) or crates you've spiked.

Unmapped packages seen in the corpus (candidates for future rows, each needs a verified crate and a spike): `league/glide-symfony`, `intervention/image`, `dompdf/dompdf`, `knplabs/knp-snappy`, `league/commonmark`, `league/html-to-markdown`, `ezyang/htmlpurifier`, `bacon/bacon-qr-code`, `pragmarx/google2fa`, `onelogin/php-saml`, `league/oauth2-client`, `phpseclib/phpseclib`, `socialiteproviders/*`.
