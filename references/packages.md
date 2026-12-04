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
| `laravel/sanctum` | yellow | No built-in API tokens; Sanctum-compatible guard in `auth-sessions.md` keeps existing tokens |
| `tightenco/ziggy` | yellow | Frontend `route()` names become handler paths |
| `laravel/chisel` | green | Install-time tool that strips starter-kit features; not used at runtime |
| `laravel/wayfinder` | yellow | Generated TypeScript route helpers (`@laravel/vite-plugin-wayfinder`); regenerate from the Rust routes or hard-code the URLs |
| `livewire/livewire`, `livewire/volt`, `filament/*` | red | PHP-only UI stacks; see `livewire-filament.md` (keep in PHP, or rewrite in Inertia or Jinja) |
| `laravel/nova` | red | Not supported (commercial, closed source): keep it in PHP under your own licence |
| Any `require-dev` package | green | Dev-only, not shipped |

Unmapped packages seen in the corpus (candidates for future rows, each needs a verified crate and a spike): `league/glide-symfony`, `intervention/image`, `dompdf/dompdf`, `knplabs/knp-snappy`, `league/commonmark`, `league/html-to-markdown`, `ezyang/htmlpurifier`, `bacon/bacon-qr-code`, `pragmarx/google2fa`, `onelogin/php-saml`, `league/oauth2-client`, `phpseclib/phpseclib`, `socialiteproviders/*`.
