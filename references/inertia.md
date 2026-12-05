# Inertia (inertia-laravel) → `laravel::inertia`

Checked against the laravel-rust 0.1.4 docs (`docs/inertia.md`, `routing.md`, `urls.md`), not a spike. Inertia is on by default (`inertia` Cargo feature); the skeleton already registers `HandleInertiaRequests` on the `web` group.

| PHP (inertia-laravel) | Laravel Rust | Notes |
| --- | --- | --- |
| `return Inertia::render('Users/Show', ['user' => $user])` | `inertia::render("Users/Show", props! { user })` → returns `Page` | `use laravel::inertia::{self, Page, props}`. `()` for no props; any `Serialize` struct also works |
| `Route::inertia('/about', 'About')` | `route.inertia("/about", "About")` | Page gets only shared props |
| Conditional array keys | `if` / `if let` blocks inside `props!` | False branch omits the key (not `null`); use `inertia::null()` to match branch types |
| camelCase keys (`'canEdit' => ..`) | `canEdit => can_edit` | Keys keep the exact casing written; no auto camelCase |
| `$hidden` on models | `#[serde(skip)]` on the field | `PasswordHash` / `RememberToken` are never serializable |
| `class HandleInertiaRequests extends Middleware` | `impl inertia::Middleware for HandleInertiaRequests` in `src/http/middleware` | All trait methods have defaults |
| Registered in `bootstrap/app.php` `web(append: ..)` | `middleware.web(\|web\| web.append(inertia::middleware(HandleInertiaRequests)))` in `src/app.rs` | `inertia::render` outside `web` (e.g. api routes) = server error |
| `share(Request $r)` returning `array_merge(parent::share($r), [..])` | `async fn share(&self, request: &Request) -> laravel::Result<Props>` → `Ok(props! { .. })` | Runs before the handler; may query DB and use `?` |
| `'auth' => ['user' => $request->user()]` | `let user: Option<User> = request.user().await?;` → `auth => json!({ "user": user })` | Guests get `null` |
| Shared closure `fn () => ..` | `inertia::lazy(async move \|\| ..)` | Can't borrow `request`; clone `request.session()?` and move it in |
| `protected $rootView = 'app'` / `rootView()` | `fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html>` → `page.view("layouts.inertia").render()` | Default root view is `resources/views/app.html` |
| `->withViewData('theme', 'dark')` | `.with_view_data("theme", "dark")` on `render` | |
| `@inertia` / `@inertiaHead` | `{{ inertia }}` / `{{ inertia_head }}` | Also `{{ page }}`, `{{ vite(..) }}`, `{{ vite_react_refresh() }}` |
| `version(Request $r)` | `fn version(&self) -> Option<String>` | Default hashes the Vite manifest (as PHP does) |
| `Inertia::lazy(fn)` (v1) / `Inertia::optional(fn)` | `inertia::optional(async move \|\| ..)` | Sent only when a partial reload asks for it. **Not** Rust `inertia::lazy` |
| `Inertia::defer(fn, 'group')` | `inertia::defer(async move \|\| ..).group("group")` | `.rescue()` keeps one failure from sinking the group |
| `Inertia::always($v)` | `inertia::always(value)` | |
| `Inertia::merge($v)` | `inertia::merge(value)` | |
| `Inertia::once(fn)` | `inertia::once(..)`, `.until(7.days())`, `.fresh_if(cond)` | |
| `Inertia::scroll($paginator)` | `inertia::scroll(paginator)` / `inertia::scroll_with(async \|\| ..)` | |
| `->when($cond, ..)` on a prop | `.when(condition, \|prop\| ..)` | |
| Partial reloads (`only` / `except`) | Handled by the middleware; no handler change | Test with `reload_only(&[..])` / `reload_except(&[..])` |
| `$request->validate([..])` / FormRequest → `errors` prop | `Valid<T>` or `request.validate::<T>().await?` | Failure redirects back and fills `errors` |
| Error bags: `errorBag` on `useForm` / `<Form>` | `#[validate(.., form = "login")]` on the input struct; the page gets `errors.login.email`, and `<Form errorBag="login">` scopes `errors` to it. Several forms of one type on a page: a hidden `_form` field names each | Docs (validation.md, Inertia) |
| `throw ValidationException::withMessages([..])` | `invalid!(name => "..")` | `use laravel::validation::invalid` |
| `Inertia::flash('toast', ..)` (v3) | `inertia::flash("toast", "..")?` / `.flash(..)` on `render` / `inertia.flash(..).back()` (`Inertia` handler arg) | Lands in `page.flash`, not props |
| `redirect()->with('success', ..)` + `'flash' => [...]` in `share()` | `Redirect::back().with("success", "..")` + `success => request.session()?.get::<String>("success")` in `share` | Ping CRM style; arrives as a prop. Or switch to `inertia::flash` (then the page reads `usePage().flash` — frontend change) |
| `return redirect()->route(..)` after a form post | `Ok(redirect!(posts::show, &post))` → `laravel::Result<Redirect>` | 302 → 303 automatic after `PUT`/`PATCH`/`DELETE` |
| `Inertia::location($url)` | `inertia::location("https://..")` → `laravel::Result<HttpResponse>` | External URL or forced full reload |
| Exception handler rendering an `Error` page | `fn error_page(&self) -> Option<&str> { Some("Error") }` | Page gets `error.status` / `error.message`; per-error pages via `request.inertia()?.render(..)` in a `with_errors` renderer |
| 419 → redirect back (`respond(..)` in bootstrap) | `errors.respond(..)` returning `Redirect::back().status(303).with("status", ..)` when `X-Inertia` is set | |
| `Inertia::encryptHistory()` / `config('inertia.history.encrypt')` | `fn configure(&self, config: inertia::Config)` → `config.encrypt_history(true)`, or `.encrypt_history(true)` on `render` | |
| `Inertia::clearHistory()` on logout | `inertia::clear_history()?` | |
| SSR (`config/inertia.php` `ssr.enabled`) | `INERTIA_SSR=true` in `.env` | Prod: `npm run build:ssr` + `node bootstrap/ssr/app.js`; falls back to CSR |
| `$response->assertInertia(fn (Assert $page) => $page->component(..)->has(..)->where(..))` | `.assert_inertia().component(..).has(..).equals(..)` | `component()` checks the page file exists; `scope`/`first`/`each` + `etc()` |
| `$request->header('X-Inertia-Purpose') === 'prefetch'` | `request.prefetch()` | |

Unmapped → `PORT-TODO` (yellow): `Inertia::share()` called outside the middleware (e.g. in a service provider or controller), `Inertia::deepMerge`, merge modifiers like `matchOn` / `prepend`, `config/inertia.php` options other than SSR / history encryption, Ziggy / Wayfinder JS route helpers.

Notes:
- PHP `Inertia::lazy` (v1) means "only on partial reload"; Rust `inertia::lazy` means "evaluate when rendered" (like a PHP shared closure). Map PHP `lazy` → Rust `optional`.
- Prop callbacks run after the handler returns: capture owned values with `async move` (clone ids etc.). Callbacks may return `laravel::Result` and use `?`.
- The JS/TS pages (`resources/js/pages/**`, React/Vue/Svelte) usually stay unchanged; the component name in `render` must match the file path. The 0.1.4 docs only show React and say the skeleton is React + TS + Vite Plus; Vue/Svelte adapters are client-side Inertia, not documented here.
- Ziggy / Wayfinder (`route('x')` in JS): the docs mention neither. Pages in the docs use literal URLs (`<Link href="/posts">`); server-side `route!(handler, ..)?` can build URLs to pass as props. How to replace Ziggy/Wayfinder is the app's own choice → `PORT-TODO`.
- Flash shape changes are frontend changes: keep the PHP `share()` shape (session read in `share`) to leave pages untouched.
- Outside debug mode the root view, Vite manifest and SSR bundle are cached at startup: restart after rebuilding assets.
