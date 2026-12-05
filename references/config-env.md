# Config, env, features, middleware

Checked against the laravel-rust 0.1.4 docs (configuration, deployment, database, encryption, session, cache, logging, filesystem, middleware, mail, queues, redis, broadcasting); not a spike.

| PHP .env / config | Laravel Rust | Notes |
| --- | --- | --- |
| `APP_KEY` | `APP_KEY` (same value) | Copy the PHP key verbatim (`base64:...` form, as in the docs' examples). It encrypts cookies/session and signs URLs. Default cipher `AES-256-CBC` = PHP default; Rust decrypting PHP bytes is verified in the spike (see traps #1 for `serialize()`) |
| `APP_CIPHER` | `APP_CIPHER` | `AES-256-CBC` (default), `AES-128-CBC`, `AES-128-GCM`, `AES-256-GCM`. Must match PHP or old ciphertext is unreadable |
| `APP_PREVIOUS_KEYS` | `APP_PREVIOUS_KEYS` | Comma-separated, exactly as set in `APP_KEY` |
| `APP_NAME` | `APP_NAME` | Templates/mail get `app_name`; cookie and cache prefixes derive from it |
| `APP_ENV` | `APP_ENV` | Unset = `production`. `laravel::config().app.env.is_local()` |
| `APP_DEBUG` | `APP_DEBUG` | Must be `true`/`false`; anything else refuses to boot |
| `APP_URL` | `APP_URL` | Also the trusted host in production (other hosts get 400; see `trust_hosts`) |
| `APP_TIMEZONE` | none | No app-wide timezone; everything is UTC. Convert with `in_tz` / template `date(tz="..")` (traps #5) |
| — | `APP_BASE_PATH` | Set in the process manager, not `.env` |
| — | `SERVER_HOST`, `SERVER_PORT`, `SERVER_SHUTDOWN_TIMEOUT` | Default `127.0.0.1:8000`; use `0.0.0.0` in containers |
| `DB_CONNECTION` | `DB_CONNECTION` | Connection name (default `postgres`) |
| `DB_HOST/PORT/DATABASE/USERNAME/PASSWORD` | `DATABASE_URL` | One URL; scheme picks driver: `postgres://`, `mysql://`, `mariadb://`, `sqlite:`. MariaDB must use `mariadb://` (traps #7). Single-quote a URL containing `$` |
| `DB_URL` | `DATABASE_URL` | |
| — | `LimitBody` JSON keys | 0.2.0+: the total length of all JSON keys in a request (each with its parent prefixes) is capped at 10× the route's `LimitBody` (20 MB at the default 2 MB) → `413`; validation errors capped at 256 KB. Only huge, deeply nested JSON bodies notice |
| — | `DB_STICKY` | 0.2.0+: on by default. After a write, the rest of that request, job or command reads from the writer (PHP's `sticky` option, which defaults to off). `DB_STICKY=false` to turn it off |
| — | `DB_MAX_CONNECTIONS`, `DB_TIME_PRECISION` | Pool size (default 10); fractional-second digits 0-6 (default 6) |
| `CACHE_STORE` | `CACHE_STORE` | `memory` (unset default), `database`, `redis`, `failover`, `discard`. No `file`/`memcached`/`array` store |
| `CACHE_PREFIX` | `CACHE_PREFIX` | |
| `SESSION_DRIVER` | `SESSION_DRIVER` | `database`, `redis`, `file`, `cookie` (unset default), `memory`. Sessions are not shareable with PHP (see auth-sessions.md) |
| `SESSION_LIFETIME`, `SESSION_ENCRYPT` | same | Minutes, default 120 |
| `SESSION_COOKIE`, `SESSION_DOMAIN`, `SESSION_SECURE_COOKIE`, `SESSION_SAME_SITE`, `SESSION_EXPIRE_ON_CLOSE` | same | |
| `SESSION_CONNECTION`, `SESSION_TABLE` | same | Table default `sessions`; migration `laravel::session::table!();` |
| `QUEUE_CONNECTION` | `QUEUE_CONNECTION` | `database` (default), `redis`, `sqs`, `cloud`, `sync`, `discard` |
| `DB_QUEUE_CONNECTION`, `DB_QUEUE_TABLE`, `DB_QUEUE`, `REDIS_QUEUE_CONNECTION`, `REDIS_QUEUE` | same | Table default `jobs` |
| `MAIL_MAILER` | `MAIL_MAILER` | `log` (default), `resend`, `ses`, `failover`. **No SMTP transport** |
| `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | same | |
| `RESEND_API_KEY` | `RESEND_API_KEY` | |
| `FILESYSTEM_DISK` | `FILESYSTEM_DISK` | Disks `local` (`storage/app/private`), `public`, `s3` |
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_DEFAULT_REGION`, `AWS_BUCKET`, `AWS_URL`, `AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT` | same | S3 disk; SES also reads `AWS_SESSION_TOKEN`, `SES_CONFIGURATION_SET` |
| `REDIS_HOST/PORT/PASSWORD` | `REDIS_URL` | e.g. `rediss://app:secret@host:6380`; default `redis://127.0.0.1:6379` |
| `REDIS_DB`, `REDIS_CACHE_DB` | same | Defaults 0 and 1. Also `REDIS_CACHE_CONNECTION`, `REDIS_CACHE_LOCK_CONNECTION` |
| `LOG_CHANNEL` | `LOG_CHANNEL` | Comma list of `stderr` (default), `stdout`, `daily`. No `stack`/`single`/`slack`/`papertrail` |
| `LOG_LEVEL` | `LOG_LEVEL` (or `RUST_LOG`) | `trace`/`debug`/`info`/`warn`/`error`/`off`; tracing filter syntax. PHP `warning`/`notice`/`critical` etc. must be renamed |
| — | `LOG_FORMAT`, `LOG_DAILY_DAYS`, `LOG_{DAILY,STDERR,STDOUT}_LEVEL` | `text`/`json`; daily keeps 14 days |
| `BROADCAST_CONNECTION`, `REVERB_*` | same | `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` |
| `BCRYPT_ROUNDS` | `BCRYPT_ROUNDS` | Default 12 |

## `config('x.y')` and `config/*.php`

- Read: `laravel::config().app.name`, `.session.lifetime`, etc. One typed section per subsystem (`app`, `session`, `mail`, ...); misspelled keys are compile errors. In handlers, `Section<App>` works too.
- `config/*.php` with only `env()` calls: drop it; the framework reads the env vars above itself.
- `config/*.php` needing code (extra DB connection, disk, cache store, mailer, log channel): a `#[config::section] fn x(env: &Env) -> X` in `src/config/x.rs` starting from `X::from_env(env)` (e.g. `Database::from_env`, `Filesystems::from_env`, `Logging::from_env`, `Session::from_env`), then `add_connection` / `add_disk` / `add_store` / `add_mailer`. Add `mod x;` to `src/config/mod.rs`.
- `env('X', default)`: `env.get("X").unwrap_or(default)` (typed, `None` if unset); `env.require("X")` refuses boot if missing.
- `config/services.php` keys: a `#[derive(Clone, Section)]` struct in `src/config/services.rs`, fields tagged `#[env("STRIPE_KEY", required)]`, `default = ..`, `seconds`/`minutes`, `separator = ","`. Read with `Section<Stripe>` or `laravel::config().section::<Stripe>()`. No registration needed.
- Service providers read `app.config()` (global `laravel::config()` isn't ready yet). Tests: `.with_env("X", "v")`.

## Cargo features (`laravel-rust = { version = "0.1", features = [..] }`)

| Driver | Feature |
| --- | --- |
| PostgreSQL / MySQL+MariaDB / SQLite | `database-postgres` / `database-mysql` / `database-sqlite` (none = no `laravel::db`, and no database session/cache/queue) |
| Redis (session, cache, queue) | `redis` |
| S3 disk | `s3` (Laravel Cloud buckets need none) |
| SQS / Cloud queues | `sqs` |
| SES mailer | `ses` (Resend, log need none) |
| Local Reverb server (`reverb:start`) | `reverb` (publishing to Cloud-managed Reverb needs none) |

## Custom middleware

- `handle($request, Closure $next)` becomes `#[middleware] pub async fn x(request: Request, next: Next) -> laravel::Result<Response>` (or `-> Response` if infallible), in `src/http/middleware`. `return $next($request)` = `Ok(next.run(request).await)`; `abort(403)` = `laravel::abort!(403)`. Code after `next.run` is "after" middleware (e.g. `response.with_header(..)`).
- Injected args (`Auth<User>`, services, `Section<T>`) go **before** `request`. Route params (`role:admin`) go **after** `next` as `Clone` typed args: `.middleware(ensure_role(Role::Admin))`.
- Global (`$middleware` / `->append()`): `src/app.rs` `.with_middleware(|middleware, config| { middleware.append(x); })`, or `prepend`. Global runs before session/routing: no session or user there.
- Groups: `middleware.web(|web| web.append(x))` / `middleware.api(..)`. Custom group: `MiddlewareGroup::new().with(A).with(B)`.
- Route / alias middleware: `route.get(..).middleware(X)`, tuple for several, `route.middleware(X).group(..)`. No string aliases: use the type/function. `withoutMiddleware` = `.without_middleware::<T>()` (not for global).
- Defaults: `middleware.replace(PreventRequestForgery::new().except(["webhooks/*"]))`, `replace(TrimStrings::except([..]))`, `remove::<ConvertEmptyStringsToNull>()`. `VerifyCsrfToken::$except` maps to `PreventRequestForgery::except`.
- `TrustProxies::$proxies`: `middleware.trust_proxies(["10.0.0.0/8"])`; `'*'` = `trust_proxies(["*"])` (only if the LB overwrites `X-Forwarded-For`). Auto-trusted on Laravel Cloud. `TrustHosts`: `middleware.trust_hosts([..])` (replaces the APP_URL default).

## Unmapped → PORT-TODO

- `APP_TIMEZONE`, `APP_LOCALE`/`APP_FALLBACK_LOCALE`, `APP_MAINTENANCE_*`: not in the docs.
- SMTP / Mailgun / Postmark / sendmail (`MAIL_HOST`, `MAIL_PORT`, ...): no transport; write a custom transport or switch to Resend/SES.
- Cache `file`, `memcached`, `dynamodb`, `array` stores; log `stack`/`single`/`slack`/`papertrail` channels.
- `DB_SOCKET`, `DB_CHARSET`, SSL options: build `ConnectionConfig::mysql/mariadb(..)` from SQLx options in `src/config/database.rs`.
