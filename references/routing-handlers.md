# Routes and controllers → routes and handlers

| PHP | Rust | Notes |
| --- | --- | --- |
| `Route::resource('chirps', ChirpController::class)->only([...])` | `resource!(chirps::{index, store, edit, update, destroy})` | Module `src/http/handlers/chirps.rs`; param is the singular (`{chirp}`) |
| `->middleware(['auth'])` | `route.middleware(Authenticate).group(\|route\| { .. })` | `use laravel::auth::Authenticate` |
| Named login route for guest redirects | `#[laravel::auth::page(login)]` on the login handler | Without it, guests get 401, not a redirect |
| `ChirpController@index` | `pub async fn index(..)` in the module | One module per controller |
| Route model binding `Chirp $chirp` | handler arg `chirp: Chirp` | 404 when missing |
| `$request->user()` | `Authenticated(user): Authenticated<User>` | |
| `return view('chirps.index', [..])` | `Ok(view("chirps.index", data! { chirps, .. }))` → `laravel::Result<View>` | |
| `return redirect(route('chirps.index'))` | `Ok(redirect!(index))` → `laravel::Result<Redirect>` | Handler path, compile-checked |
| `Model::with('user')->latest()->get()` | `Model::query().with(Model::user).latest(Model::created_at).get().await?` | `Model::latest()` does **not** exist (bundled skill example is wrong) |
| `$user->chirps()->create($v)` | `create!(Chirp { user_id: user.id, message: input.message }).await?` | |
| `$chirp->update($v)` | `update!(chirp { message: input.message }).await?` (needs `mut chirp`) | |
| `$chirp->delete()` | `chirp.delete().await?` | |

`route:list --json` differences for parity: PHP `uri` has no leading `/`; `method` is `"GET|HEAD"` text vs an array; PHP has `name`, Rust has `handler`; PHP lists vendor routes (`sanctum/csrf-cookie`, `storage/{path}`).
