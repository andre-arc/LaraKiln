# Livewire, Filament and Nova apps

Researched Dec 2, 2026 against laravel-rust 0.1.4. Livewire, Filament and Nova have **no Laravel Rust equivalent**, and that won't change by porting code: they run in PHP. The framework docs never mention them; the Rust answer for interactive UI is Inertia (React, Vue, Svelte, SSR), plus Jinja views with fragments.

> **Nova disclaimer:** Laravel Nova is not supported. Nova is commercial, closed-source software from Laravel. LaraKiln doesn't port, convert or copy Nova code or its UI, and isn't affiliated with or endorsed by Laravel. Apps that use Nova get a red audit item: keep the Nova panel in PHP (behind the strangler config) under your own Nova licence, and port the rest of the app.

## Why they can't be ported directly

- A Livewire component's state and logic live in PHP. The browser posts to `/livewire/update` with a snapshot signed with `APP_KEY`, and PHP re-renders the component. Nothing in Rust can answer those requests, so a Livewire page can't be half-moved.
- Filament and Nova are whole PHP applications (resources, forms, tables, actions) built on Livewire or Vue + PHP. Porting means rebuilding the admin, not translating it.

## The four strategies

Pick per area of the app, not per app.

| Strategy | Use for | Cost | Risk |
| --- | --- | --- | --- |
| **1. Keep in PHP** (strangler by path) | Filament/Nova admin panels; Livewire areas nobody is rewriting yet | Low: run both apps, Nginx routes `/admin*` and `/livewire/*` to PHP | Admins log in to each app separately (sessions aren't shareable). PHP keeps owning migrations while it runs |
| **2. Livewire → Inertia, in PHP first, then port** | User-facing Livewire pages | Medium–high: a UI rewrite | Lowest risk path: the UI rewrite and the language switch happen in separate steps, each testable |
| **3. Livewire → Jinja + fragments** | Small interactions: live search, filters, pagination, toggles | Low–medium | Needs a little JS to fetch and swap the fragment. htmx is not in the docs (unverified); plain `fetch` works |
| **4. Rebuild the admin** | When the admin must leave PHP | High | Rust admin crates exist (`adminx`, `rustio-admin`, `axum-admin`) but are young and know nothing about Laravel Rust's models or auth. Not recommended yet; an Inertia admin built on the app's own handlers is safer |

**Default recommendation:**
- **Filament/Nova:** strategy 1. Admin panels get little traffic, so Rust's main gain (throughput and cost) barely applies; Laravel's own benchmark shows similar latency at low load. Port the public app and leave `/admin` in PHP until there's a reason to move it.
- **Livewire pages:** strategy 2 for real pages, strategy 3 for small widgets.

## Strategy 2 in detail: the Rosetta stone

Laravel ships the same starter app as a Livewire kit and as an Inertia React kit (the official `laravel/livewire-starter-kit` and `laravel/react-starter-kit`). They map **page for page**: 12 React pages, each with a Livewire page counterpart; the Livewire modals and sub-forms become components inside a React page. That gives a verified translation:

| Livewire | Inertia (PHP) | Then in Laravel Rust |
| --- | --- | --- |
| Page component (`new class extends Component` / `app/Livewire/*`) | Controller + `Inertia::render('settings/profile', [...])` | Handler returning `inertia::render("settings/profile", props! { .. })` |
| `mount()` filling public properties | GET action passing props | GET handler passing props |
| Public properties (`public string $name`) | Page props + form state (`<Form>` / `useForm`) | Same props; the React page doesn't change |
| Action methods (`updateProfileInformation()`) | Separate routes: `PATCH settings/profile` → `update` | `update` handler |
| `$this->validate($rules)` | `FormRequest` (`ProfileUpdateRequest`) | `#[laravel::input]` struct |
| `wire:model`, `wire:submit` | `<Form action=…>` / `useForm` | Unchanged |
| `Flux::toast(..)` | Flash message + toast in the layout | Session flash |
| Modal components (`delete-user-modal`) | React component inside the page | Unchanged |
| `#[Title('…')]` | `<Head title>` | `head` metadata or the React `<Head>` |

Why two steps: rewriting Livewire → Inertia **inside the PHP app** keeps the existing PHP tests, sessions and data. Once a page is Inertia, `larakiln feasibility` scores it green, and the Rust port keeps the React page almost untouched. Doing UI rewrite and language switch at once doubles what can break and makes failures hard to trace.

## Livewire reactivity → polling and live props (verified, 0.1.4)

Livewire's "the page updates itself" features have documented Inertia equivalents in Laravel Rust (`inertia.md#polling`, `#live-props`, `broadcasting.md`):

| Livewire | Laravel Rust + Inertia |
| --- | --- |
| `wire:poll.5s` | `usePoll(5000)` in the React page; `usePoll(5000, { only: ["stats"] })` for one prop. No WebSockets needed |
| `#[On('echo:orders,OrderUpdated')]` / `$refresh` on a broadcast | Live prop: `inertia::lazy(..).live(inertia::on(&OrderUpdated { order_id })?)`, or `inertia::on_channel::<E>(Channel::private("orders")?)` for one channel |
| Many tabs refreshing at once | `.throttle(5.seconds())`, or push values in the event with `broadcast_props` (custom `Broadcast` impl) so tabs don't call back |

Requirements: Inertia client 3.11+, Echo with `live: echo()` in `createInertiaApp`, broadcasting configured for Reverb, and `laravel reverb:start` plus a queue worker running. Private/presence channels need channel authorization (`routes/channels.rs`). `merge` props can't be live.

## Inertia vs Topcoat for Livewire pages (docs only, unverified)

[Topcoat](https://github.com/tokio-rs/topcoat) (tokio-rs, MIT, 0.12.1 on crates.io, owners `carllerche` and `pikaju`) is a separate Rust framework whose model is the closest to Livewire: components render on the server, a `#[shard]` re-renders on the server when its arguments change, and `$(...)` expressions run in the browser like Alpine, with no JS build. Compared from its README and `llms.txt` (Dec 7, 2026); nothing was ported or run.

| Livewire | Inertia on Laravel Rust (recommended) | Topcoat |
| --- | --- | --- |
| Component class + Blade view | Handler + React page (`inertia::render`) | `#[component]` / `#[page]` with the `view!` macro: HTML stays on the server, written in Rust |
| Public properties | Page props + `useForm` state in React | `signal(cx, ..)`: state lives in the browser and is sent back as a snapshot, so validate it like any client input |
| `wire:model` | `useForm` / `<Form>` | `:value=$(..)` bound to a signal, `@input` handlers |
| Action method (`wire:click="save"`) | A separate route + handler, form post | `#[procedure]` (async server function called from the browser) or a `#[route(POST)]` form |
| Re-render after a property changes | Partial reload (`only: [..]`) | `#[shard]`: re-rendered on the server whenever a `$(...)` argument changes, HTML swapped in place: the closest match |
| Alpine / `$wire.entangle` client-only state | React state | `$(...)` expressions: Rust that also compiles to JavaScript; a limited expression vocabulary, not arbitrary Rust |
| `wire:navigate` | Inertia `<Link>` | `runtime::link` (prefetch on hover by default) |
| `#[Lazy]` / placeholder | `inertia::defer` | `suspense`, `live!` |
| `wire:poll` / Echo events | `usePoll`, live props over Reverb | `runtime::connected(cx)` (WebSocket) + `live!`, SSE, or WebSockets by hand; no polling helper or broadcasting layer documented |
| `$this->validate($rules)` | `#[laravel::input]` structs | **None yet** ("Validations" is on its roadmap); validate by hand |
| Auth, policies (`$this->authorize`) | Laravel Rust guards and policies | Sessions only (bring your own user lookup); authentication is on its roadmap. Shard and procedure endpoints **bypass page and layout guards**: authorize inside every one |
| Eloquent models | The app's own `#[model]`s | Toasty (tokio-rs ORM): a second model layer for the same tables |
| Queues, mail, events | Laravel Rust's | Mail (SMTP) only; background jobs are on its roadmap |
| Same app as the rest of the port | Yes | No. Topcoat can expose itself as a tower service, but the Laravel Rust docs (0.1.4) have no way to mount one; it runs as a second server behind path routing, with its own sessions |
| Maturity | Official, documented in Laravel Rust | "Early-stage and experimental. Expect breaking changes." |

Takeaway: Topcoat copies Livewire's way of working more closely (server state, server re-render, no React rewrite), but in a Laravel Rust port it means a second framework, ORM and session store with no validation or auth yet. Inertia stays the recommendation for strategy 2. Topcoat is worth a spike only for a mostly-Livewire app that the user would rather rebuild as a standalone Rust app, or once Laravel Rust can mount tower services; port one page of `laravel/livewire-starter-kit` both ways before recommending it.

## Not recommended: Dioxus LiveView on the Axum router (unverified)

Sometimes suggested as a "pure Rust Livewire". Laravel Rust is built on Axum, and handlers accept any Axum extractor (`handlers.md`), but the 0.1.4 docs have **no API for mounting a raw Axum router or tower service** (`nest_service`, `merge`). Even if it can be done, a LiveView island bypasses Inertia, the auth guards, `#[laravel::input]` validation and the test helpers, and it keeps a WebSocket and server-side state per open page. Needs a spike before LaraKiln recommends it; until then use live props or polling.

## What LaraKiln does with these apps

- `larakiln feasibility` keeps Livewire, Filament and Nova **red**: a Livewire page can't be half-moved, and hard rule 3 forbids guessing a mapping.
- Planned: show a strategy per red item (keep in PHP / Inertia / Jinja fragments), and a partial-port verdict ("N of M routes can move now; `/admin` stays in PHP").
- Planned (Pro 1.1): port Filament resources to Rust handlers + Inertia React admin pages; custom pages and plugins stay in PHP as `PORT-TODO`. Nova is not supported: keep it in PHP (strategy 1).
- Planned (Pro candidate): an assisted Livewire → Inertia rewrite inside the PHP app, using the starter-kit pair as the reference corpus.

## Sources

- Laravel Rust 0.1.4 on-disk docs: no mention of Livewire, Filament or Nova; `views.md` "Rendering fragments"; `inertia.md` (Polling, Live props, Broadcast new values); `broadcasting.md`; `websockets.md` (Reverb). No docs for mounting raw Axum routers.
- `laravel/livewire-starter-kit` vs `laravel/react-starter-kit` (page-for-page comparison above).
- Flavio Copes, "The complete guide to Laravel Rust": Livewire is tied to PHP/Blade and has no Rust port; Inertia v3 is the default for interactive UI (secondary source).
- Spatie, "Livewire and Inertia: how we love and use both"; Laracasts thread on Livewire vs Inertia (a Livewire component ≈ controller + page).
- docs.rs: `adminx`, `rustio-admin`, `axum-admin` (maturity unverified).
