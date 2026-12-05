# Traps (found in the spike)

1. **`Crypt::encrypt($v)` (default) stores PHP `serialize()` text.** Rust decrypts the bytes but can't parse them. `encryptString` and the `encrypted`/`encrypted:array` casts are fine. Audit: flag `Crypt::encrypt(` without `, false`; re-encrypt those values as JSON before cutover.
2. **Unloaded relations panic (500).** Every relation a view or handler reads needs `.with(..)`. Replay every GET route to find misses; the error names the fix.
3. **Bundled skills have wrong examples on 0.1.4** — trust the on-disk docs over the skills:
   - `Post::latest()` doesn't exist → `Post::query().latest(Post::created_at)`.
   - `app.acting_as(&user).post(..)` doesn't exist → `app.post(..).acting_as(&user)`.
4. **Route names don't exist in Rust.** `route('chirps.edit')` becomes a handler path (`route!(chirps::edit, ..)` / `route("chirps::edit", ..)`). Keep a name → handler table from both `route:list --json` outputs.
5. **Template dates render in UTC** unless `tz=".."` is passed; PHP used `APP_TIMEZONE`.
6. **`auth()` isn't available in templates** — pass what the view needs from the handler.
7. **Observers become listeners, and they run after commit.** Model events exist (`Created<M>`, `Updated<M>`, `Deleted<M>` from `laravel::model`, since 0.1.4), but there's no observer class: each observer method is a `#[listener]`. Listeners wait for the surrounding transaction to commit (factories run in one) — use `#[listener(at_dispatch)]` if the listener's writes must roll back with it. Bulk `insert`/`upsert`/query updates fire nothing; PHP's `WithoutModelEvents` is `#[seeder(without_events)]`.
8. **`acting_as(&user)` uses the struct you pass.** After a request changes the user (verifies the email, renames them), re-fetch it before the next `acting_as`, or the handler sees the old values.
9. **A paginator in a template is an object.** Loop over `paginator.data`, not the paginator.
10. **`EmailVerification::verify()` sets `email_verified_at` again** on a verified user. Keep PHP's `hasVerifiedEmail()` early return.
11. **MariaDB needs a `mariadb://` URL** (feature `database-mysql`) so the query builder emits MariaDB SQL.
12. **Framework tables store times differently.** PHP keeps `sessions.last_activity`, `cache(_locks).expiration`, `jobs.reserved_at/available_at/created_at` and `job_batches` times as integer Unix seconds; Laravel Rust's drivers write timestamps there. A literal port fails on the first insert ("Out of range value for column `last_activity`"). Use the skeleton's tables or `table.timestamp(..)` (codegen does this). Ported tests don't catch it unless they use the database driver; run the release build once before cutover.
13. **Ported HTTP tests don't see the page.** A Blade component tag that wasn't converted renders as an invisible unknown element, a layout without `app.js` loses Alpine, and a mangled string still contains the words a test looks for. Before cutover, click through the main flows in a browser on both apps and compare each page's visible text (chirper-tdd: 2 bugs found this way after 47/47 tests passed).
14. **On laravel-rust 0.2.0, adding a column while the app runs breaks PostgreSQL and SQLite.** Model queries select `table.*` through prepared statements; after a migration adds a column, PostgreSQL fails every model read with `cached plan must not change result type` and SQLite returns nothing until the processes restart. MySQL/MariaDB re-prepare and work. Restart the app right after migrating. Fixed on GitHub's `0.x` (#886), not yet released.
