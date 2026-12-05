# Auth, policies, sessions

| PHP | Rust | Verified |
| --- | --- | --- |
| `$2y$` bcrypt hashes | `laravel::hash::check` accepts `$2y$`, `$2a$`, `$2b$` | Yes |
| `class ChirpPolicy { update(User, Chirp): bool }` | `pub struct ChirpPolicy; #[policy] impl ChirpPolicy { pub fn update(user: &User, chirp: &Chirp) -> bool { .. } }` in the model file | Yes |
| `$chirp->user()->is($user)` | `user.id == chirp.user_id` | Yes |
| `Gate::authorize('delete', $chirp)` | `user.authorize(ChirpPolicy::delete, &chirp).await?` (403 on deny) | Yes |
| Sanctum `auth:sanctum` | Custom `RequestGuard` below + `route.middleware(Authenticate::via::<SanctumTokens>())` | Yes |
| `Auth::attempt(..)` + `RateLimiter` in Breeze's `LoginRequest` (5 tries per email\|ip) | `auth.attempt(&email, &password).remember(remember)` with `rate_limit::check` / `hit` / `clear` on a `ValidRequest<Login>` (rate-limiting.md) | Yes (Ping CRM) |
| `Route::middleware('guest')` | `route.middleware(RedirectIfAuthenticated).group(..)`; mark the home handler `#[laravel::auth::page(home)]` | Yes (Ping CRM) |
| `Auth::logout()` + `session()->invalidate()` + `regenerateToken()` | `auth.logout().await?` does all three; add `inertia.clear_history()` on Inertia apps | Yes (Ping CRM) |
| `->name('login')` route | `#[laravel::auth::page(login)]` on its handler, or `Authenticate` has nowhere to send guests | Yes |
| `auth()->user()` on a page guests also see | `auth: Auth<User>` then `auth.user().await?` (`Option<User>`); `Authenticated<User>` would turn guests away | Yes (Chirper) |
| Sessions | Not shareable with PHP (Rust signs a password-hash fingerprint into each session). Users log in once after cutover | Docs |

## Sanctum-compatible guard

Existing tokens keep working: Sanctum stores `sha256(plaintext)` of `{id}|{plaintext}` in `personal_access_tokens`. Needs `cargo add sha2 hex`.

```rust
#[singleton]
pub struct SanctumTokens;

impl RequestGuard for SanctumTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(bearer) = request.bearer_token() else { return Ok(None) };
        let plain = bearer.split_once('|').map_or(bearer, |(_, p)| p);
        let hash = hex::encode(Sha256::digest(plain));

        let Some(token) = PersonalAccessToken::query()
            .with(PersonalAccessToken::user)
            .filter(PersonalAccessToken::token.eq(hash))
            .first()
            .await?
        else { return Ok(None) };
        if token.expires_at.is_some_and(|at| at < laravel::now().into()) {
            return Ok(None);
        }
        Ok(Some((*token.user).clone()))
    }
}
```

Ignores `tokenable_type` and abilities; add both if the app uses non-user tokenables or `tokenCan`.
