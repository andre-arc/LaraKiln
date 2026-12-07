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
| `spatie/laravel-translatable` | green | Official crate `spatie-laravel-translatable`. Same JSON column format as PHP (raw unicode, `meta->description` nested keys); `impl HasTranslations` on the model, read with `model.translations(&Translatable { locale, fallback_locale, .. })`, write with `set_translation(...)` then `update!` (verified: PHP 6.15 ↔ crate 0.1.4, both ways) |
| `spatie/laravel-activitylog` | green | Official crate `spatie-laravel-activitylog`. Targets PHP **v5**'s `activity_log` table (`attribute_changes` column); a v4 table (`properties` only, `batch_uuid`) needs PHP's v5 upgrade migration first. Register `service_provider().without_migrations()`, `observe::<Article>(events)` in `with_events`, mirror `getActivitylogOptions()` in `impl ActivityModel`, and set `#[model(morph = "App\\Models\\Article")]` on subjects and causers or PHP can't resolve them. Causer: `with_causer(Some(ModelRef::of(&user)), async { ... })`; manual entries: `ActivityLog::default().activity().performed_on_model(..)?.caused_by_model(..)?.event(..).in_log(..).with_property(..).log(..)` (verified: PHP 5.1.6 ↔ crate 0.2.3; created, updated, deleted and manual entries both ways, dirty-only logging matches) |
| `spatie/laravel-query-builder` | green | Official crate `spatie-laravel-query-builder`. See the recipe below: results matched PHP on 23 of 26 query strings; the rest are error-status and typed-filter differences (verified: PHP 7.3.10 ↔ crate 0.1.1) |
| `spatie/laravel-medialibrary` | green | Official crate `spatie-laravel-medialibrary`. Share PHP v11's table and files: `library.use_php_media_model::<PhpMediaRecord>()?`, register it with `services.instance(library)`, `service_provider().without_migrations()`, and add a disk with PHP's name and root (`LocalDisk::new("storage/app/public").mount("/storage").public()`). Owners: `ModelRef::new("App\\Models\\Article", id)`. Mirror PHP's conversion definitions; PHP and Rust queue payloads differ, so use separate media queues (verified without conversions: PHP 11.23 ↔ crate 0.1.6; rows, paths `{id}/{file}`, custom properties, order and URLs read both ways; deletion and conversions not tested) |
| Other `spatie/laravel-*` with an official crate (list below) | yellow | Official crate `spatie-laravel-*` exists; LaraKiln hasn't verified it. Read its README's PHP section first |
| `intervention/image` | yellow | No drop-in crate: write the resize function with `image` (image-rs), `jpeg-encoder` and `webp`; recipe below. Resize, crop, EXIF orientation and encoding verified against BookStack's `ImageResizer`; drawing, text and watermarks aren't mapped |
| `league/commonmark` | yellow | `comrak` (kivikakk, gjtorikian): byte-identical HTML for the CommonMark core plus the table, task list and strikethrough extensions; recipe below. Custom renderers become `create_formatter!` overrides; other league extensions (autolink, footnotes, heading permalinks, front matter, smart punctuation, ...) aren't verified |
| `ssddanbrown/htmldiff` | yellow | No usable crate: port the library (MIT, ~1,100 lines of PHP, itself a port of htmldiff.net) by hand and test it against the PHP output below. `htmldiff` 0.1 (2018) matched 0 of 12 cases |
| `pragmarx/google2fa`, `pragmarx/google2fa-laravel` | yellow | `totp-rs` (constantoine); recipe below. Same codes and the same ±1-step window as google2fa 9 for existing secrets, including older 80-bit ones (use `build_noncompliant()`: `build()` refuses them and would lock those users out) |
| `bacon/bacon-qr-code` | yellow | `qrcode` (kennytm), SVG renderer; recipe below. Matrices differ from bacon's (bacon adds a charset header) but encode the same text: verified by decoding with `rqrr` |
| `ezyang/htmlpurifier`, `xemlock/htmlpurifier-html5`, `mews/purifier`, `stevebauman/purify` | yellow | `ammonia` (notriddle, rust-ammonia org); recipe below. Security boundary: tested on 110 XSS vectors (BookStack's own plus extras), with no dangerous output from ammonia or HTMLPurifier. Content: 942 of 1,025 inputs produce the same DOM; differences listed in the recipe. Port each app's purifier config by hand: it decides what content survives |
| `league/html-to-markdown` | yellow | `htmd` (letmutex, Apache-2.0); recipe below. Passes BookStack's 7 conversion tests with its custom converters rebuilt as handlers. On 1,137 inputs: 572 byte-identical, 848 render to the same HTML; where they differ, htmd's Markdown round-trips to the input 175 times and league's 8. Avoid `html2md` (GPL-3.0) |
| `league/oauth2-client` | yellow | A custom `social::Driver`: social login does the authorize redirect, state, PKCE S256 and token exchange, which is what apps use league's client for. For BookStack's OIDC provider see the recipe below |
| `phpseclib/phpseclib` | yellow | For JWT/RSA signature checks only: `jsonwebtoken` (Keats), with the `rust_crypto` and `use_pem` features. It agreed with phpseclib 3.0 on 24 of 24 RS256 cases (keys from JWK `n`/`e` and from PEM). SSH, SFTP and other phpseclib uses: no mapping (red) |
| `socialiteproviders/*` | yellow | Built-in `microsoft` (for `microsoft-azure`/`azure`, with `MICROSOFT_TENANT`), or a custom `social::Driver` (docs examples for GitLab and Discord; Okta and Twitch below, compiled on 0.2.0). Other providers: same two patterns. Not run against the real providers |
| `league/glide`, `league/glide-symfony`, `league/glide-laravel` | yellow | A handler with the `image` crate; recipe below (verified in the Ping CRM port: crop, contain, EXIF orientation and sizes match Glide 2.3). Covers `w`, `h` and `fit=crop`/`contain`; other Glide parameters (`fm`, `q`, `dpr`, filters, watermarks, signed URLs) aren't ported |
| `knplabs/knp-snappy`, `barryvdh/laravel-snappy` | yellow | Same headless Chrome recipe as dompdf below. wkhtmltopdf itself is archived (2022); Chrome covers snappy's options: print media (default), page size, and `outline` via `generate_document_outline` (verified: nested heading bookmarks) |
| `dompdf/dompdf`, `barryvdh/laravel-dompdf` | yellow | Headless Chrome driven by `chromiumoxide`; recipe below. Same text and layout as dompdf on BookStack's export HTML. The server needs Chrome or Chromium installed. `printpdf`'s HTML mode isn't ready (no `data:` images, no checkboxes) |
| `laravel/sanctum` | yellow | No built-in API tokens; Sanctum-compatible guard in `auth-sessions.md` keeps existing tokens |
| `tightenco/ziggy` | yellow | Same freeze as Wayfinder: `php artisan ziggy:generate` writes the route list that `ziggy-js` reads; commit it and drop `@routes` from the Blade root view. Not run: no corpus app uses Ziggy |
| `laravel/chisel` | green | Install-time tool that strips starter-kit features; not used at runtime |
| `laravel/wayfinder` | yellow | Freeze the generated helpers: run `php artisan wayfinder:generate` once in the PHP app (add `--with-form` when the Vite plugin has `formVariants: true`), commit `resources/js/{routes,actions,wayfinder}` (they're in `.gitignore`), and remove the `wayfinder()` Vite plugin, which runs PHP on every build. Verified on the React starter kit: 56 files that import only each other, and all 38 page imports resolve. Keep URLs identical in the Rust routes, and edit the frozen files when routes change |
| `onelogin/php-saml` | yellow | `samael` 0.0.22 (njaremko, the repo author) with the `xmlsec` feature: login (ACS) verified against php-saml 4 on 15 signed/forged responses, see the recipe below. Needs libxmlsec1 at build (`libxmlsec1-dev`, clang for bindgen) and at runtime. Single logout verified with a hand-written redirect-binding module (samael's `UrlVerifier` breaks on ADFS and panics on bad input). SP metadata hand-written (samael's `sp.metadata()` declares the wrong logout binding and signing flags); matches php-saml. No-C alternative: a SAML-to-OIDC bridge (Keycloak, Authentik) plus the OIDC recipe |
| `livewire/livewire`, `livewire/volt`, `filament/*` | red | PHP-only UI stacks; see `livewire-filament.md` (keep in PHP, or rewrite in Inertia or Jinja) |
| `laravel/nova` | red | Not supported (commercial, closed source): keep it in PHP under your own licence |
| Any `require-dev` package | green | Dev-only, not shipped |

## Spatie's official crates (checked Dec 5, 2026)

All owned on crates.io by `freekmurze` (some also by the `github:spatie:crates` team), repos `github.com/spatie/laravel-<name>-rust`, depending on `laravel-rust >=0.1, <1.0`: activitylog, analytics, backup, csp, feed, health, honeypot, mailcoach-mailer, mailcoach-sdk, markdown, medialibrary, missing-page-redirector, newsletter, og-image, package-tools, pdf, permission, query-builder, responsecache, schedule-monitor, site-search, sitemap, slack-alerts, sluggable, stripe-webhooks, suspicious-login, tags, translatable, webhook-client, webhook-server.

**Check the owner before mapping any crate.** crates.io already has dozens of unofficial `laravel-*` crates named after PHP packages (`laravel-permission`, `laravel-sanctum`, `laravel-pdf`, …) that aren't from those packages' authors. Look up `https://crates.io/api/v1/crates/<name>/owners`; map only to the package's own vendor (Spatie → `spatie-laravel-*`, owner `freekmurze`) or crates you've spiked.

## `spatie/laravel-query-builder` recipe (verified on 7.3 / crate 0.1.1)

PHP's `QueryBuilder::for(Article::class)->allowedFilters(AllowedFilter::partial('title'), AllowedFilter::exact('score'))->allowedSorts('score', 'title')->allowedIncludes('user')->get()` becomes:

```rust
use laravel::prelude::*;
use serde_json::json;
use spatie_query_builder::{AllowedFilter, AllowedInclude, QueryBuilder, QueryBuilderRequest};

pub async fn index(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    // PHP's InvalidQuery exceptions are 400s; the crate's errors come out as 500 unless you map them.
    let qb = QueryBuilderRequest::from_request(&request).map_err(|_| laravel::abort(400))?;
    let articles = QueryBuilder::new(Article::query(), qb)
        .allowed_filters([
            AllowedFilter::partial("title", Article::title),
            AllowedFilter::exact("score").parse_strings_as::<i64>(),
        ])
        .allowed_sorts(["score", "title"])
        .allowed_includes([AllowedInclude::callback("user", |q| Ok(q.with(Article::user)))])
        .get().await
        // ponytail: also turns DB errors into 400; match on the crate's error type if that matters
        .map_err(|e| if e.status().is_server_error() { laravel::abort(400) } else { e })?;
    // An included relation: a.user.try_loaded() is Some(..) only when ?include=user was sent.
    // A #[belongs_to] user field needs its user_id column on the model.
    Ok(Json(json!(articles.iter().map(|a| json!({
        "id": a.id,
        "user": a.user.try_loaded().and_then(|u| u.as_ref().map(|u| u.name.clone())),
    })).collect::<Vec<_>>())))
}
```

Checked against PHP on 26 query strings over the same MariaDB rows. Results were identical for: no params, partial `filter[title]` (case-insensitive; `%`, `_` and `ü` matched literally; comma lists OR'd), exact `filter[score]=5,3`, `filter[user_id]`, combined filters, `sort=-score,title`, `sort=-id`, `include=user`, and empty `filter[title]=` or `sort=` (both ignored). Differences:

- Unknown filter, sort or include names (`filter[text]`, `sort=text`, `include=posts`, `include=USER`): PHP 400, Rust 500 until you map the error as above.
- A typed exact filter (`parse_strings_as::<i64>()`) rejects `filter[score]=abc` and `filter[score]=`. PHP sends `abc` to MySQL, which casts it to 0 and matches score 0, and PHP ignores the empty value. Leave out `parse_strings_as` if a client relies on that.

## `intervention/image` recipe (verified on v4)

Ported BookStack's `ImageResizer::resizeImageData` and ran both on the same JPEG (with EXIF orientations 3 and 6), PNG with alpha, WebP and animated GIF files, for its five real calls (gallery `cover(150, 150)`, display `scaleDown(1680, null)`, favicon `cover(32, 32)` as PNG, icon and book cover `scaleDown`): dimensions, crop, orientation, output format and transparency matched in every case, and file sizes were within ~10% of GD's (Dec 5, 2026: Intervention 4.2 + GD on PHP 8.5, `image` 0.25.10, `jpeg-encoder` 0.7.1, `webp` 0.3.1).

```toml
image = { version = "0.25", default-features = false, features = ["jpeg", "png", "gif", "webp"] }
jpeg-encoder = "0.7"
webp = { version = "0.3", default-features = false }
```

```rust
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use std::io::Cursor;

/// keep_ratio = Intervention `scaleDown` (fit inside, never enlarge); else `cover` (crop to fill, enlarges small images).
pub fn resize(data: &[u8], w: Option<u32>, h: Option<u32>, keep_ratio: bool, force_png: bool) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let reader = ImageReader::new(Cursor::new(data)).with_guessed_format()?;
    let format = reader.format().ok_or_else(|| std::io::Error::other("unknown image format"))?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut img = DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation); // EXIF; `orientate()` / BookStack's orientImageToOriginalExif
    let img = if keep_ratio {
        let (bw, bh) = (w.unwrap_or(u32::MAX), h.unwrap_or(u32::MAX));
        if img.width() <= bw && img.height() <= bh { img } else { img.resize(bw, bh, FilterType::Triangle) }
    } else {
        img.resize_to_fill(w.or(h).unwrap(), h.or(w).unwrap(), FilterType::Triangle)
    };
    let mut out = Vec::new();
    match if force_png { ImageFormat::Png } else { format } {
        ImageFormat::Jpeg => {
            let rgb = img.to_rgb8();
            let mut enc = jpeg_encoder::Encoder::new(&mut out, 75);
            enc.set_sampling_factor(jpeg_encoder::SamplingFactor::R_4_2_0);
            enc.encode(&rgb, rgb.width() as u16, rgb.height() as u16, jpeg_encoder::ColorType::Rgb).map_err(std::io::Error::other)?;
        }
        ImageFormat::WebP => {
            let rgba = img.to_rgba8();
            out = webp::Encoder::from_rgba(&rgba, rgba.width(), rgba.height()).encode(75.0).to_vec();
        }
        ImageFormat::Png => img.write_with_encoder(PngEncoder::new_with_quality(&mut out, CompressionType::Best, PngFilter::Adaptive))?,
        f => img.write_to(&mut Cursor::new(&mut out), f)?,
    }
    Ok(out)
}
```

Call it inside `task::spawn_blocking` (it's CPU work), reading and writing through the storage disk. Things to keep from PHP:

- **Don't use `image`'s own JPEG or WebP encoders.** Its JPEG encoder is fixed at 4:2:2 subsampling (~1.4× GD's size) and it only writes lossless WebP (20–30× bigger). Size matters when the app keeps the original if the resized file isn't smaller, as BookStack does: with `image`'s encoders that rule kept un-rotated originals the PHP app replaced.
- **Quality 75** is Intervention's default for JPEG and WebP; pass the app's value if it sets one.
- **GIFs come out as one frame**, as with GD. BookStack skips resizing animated images itself; port that check (`isAnimated`) as is.
- PHP orients only when the `exif` extension is loaded; Rust always does. Check the PHP server has `exif` before comparing outputs.
- The `webp` crate builds Google's libwebp from C sources, so the build needs a C compiler (any Laravel Rust build machine has one).
- Pixels aren't byte-identical (different resampling), so tests should compare dimensions and format, not bytes.

## `league/commonmark` recipe (verified on 2.10)

Ran BookStack's `MarkdownToHtml` setup (core + `TableExtension` + `TaskListExtension` + its custom strikethrough and list-item renderers, minus the theme hook) and the Rust code below on the 652 CommonMark 0.31.2 spec examples, 40 table/task-list/strikethrough/BookStack-content cases and 427 real Markdown files from the corpus's dependencies (2.6 MB): **all 1,119 outputs byte-identical** (Dec 5, 2026: league/commonmark 2.10.11, `comrak` 1.3.0).

```toml
comrak = { version = "1.3", default-features = false }
```

```rust
use comrak::{Arena, create_formatter, html::{ChildRendering, format_node_default}, nodes::NodeValue, parse_document};
use std::fmt::Write;

// Only needed for BookStack's custom renderers: <s> instead of <del>, class="task-list-item" on task items.
// The checkbox markup and its place inside the first paragraph are league's own, so keep those for any app.
create_formatter!(LeagueHtml, {
    NodeValue::Strikethrough(_) => |context, entering| {
        context.write_str(if entering { "<s>" } else { "</s>" })?;
    },
    NodeValue::TaskItem(ref task) => |context, node, entering| {
        if node.first_child().is_none() {
            // league makes a task only when text follows the marker: "- [ ]" stays literal.
            if entering {
                context.cr()?;
                write!(context, "<li>[{}]</li>", task.symbol.unwrap_or(' '))?;
                context.lf()?;
            }
            return Ok(ChildRendering::Skip);
        }
        if entering {
            context.cr()?;
            context.write_str("<li class=\"task-list-item\">")?;
        } else {
            context.write_str("</li>")?;
            context.lf()?;
        }
    },
    NodeValue::Paragraph => |context, node, entering| {
        let result = format_node_default(context, node, entering)?;
        if entering && node.previous_sibling().is_none()
            && let Some(NodeValue::TaskItem(task)) = node.parent().map(|p| p.data().value.clone())
        {
            context.write_str(if task.symbol.is_some() { "<input checked=\"\" disabled=\"\" type=\"checkbox\"> " } else { "<input disabled=\"\" type=\"checkbox\"> " })?;
        }
        return Ok(result);
    },
});

pub fn markdown_to_html(markdown: &str) -> String {
    let mut options = comrak::Options::default();
    options.extension.table = true;         // TableExtension
    options.extension.strikethrough = true; // StrikethroughExtension
    options.extension.tasklist = true;      // TaskListExtension
    options.render.r#unsafe = true;         // league's default html_input = 'allow', allow_unsafe_links = true
    let arena = Arena::new();
    let root = parse_document(&arena, markdown, &options);
    let mut html = String::new();
    LeagueHtml::format_document(root, &options, &mut html).expect("writing to a String can't fail");
    html
}
```

- **Without the formatter** (`comrak::markdown_to_html(md, &options)`), the core still matches all 652 spec examples; only extension output differs (`<del>`, `<input type="checkbox" disabled="" />` before the paragraph).
- **Don't use `markdown::to_html`**, though the Laravel Rust docs' views example does: it escapes raw HTML (BookStack's callouts and `<details>` blocks become text) and differs on 76 of the 652 spec examples. With GFM and HTML allowed it still differs on 10, and it autolinks bare URLs, which league's core doesn't. `pulldown-cmark` differs on 22.
- **Raw HTML passes through, as in PHP.** BookStack sanitizes the HTML afterwards; port that step too. league's `html_input => 'strip'`/`'escape'` and `allow_unsafe_links => false` have comrak options (`render.r#unsafe = false`, which writes `<!-- raw HTML omitted -->`) that LaraKiln hasn't compared.
- Laravel's own `Str::markdown()` / `inlineMarkdown()` use league's GitHub-flavoured converter (autolinks and more): not compared yet.

## `dompdf/dompdf` recipe (verified on 3.1)

There's no Rust port of dompdf. Rendered one BookStack-style export page (headings, lists, task list, table, code, blockquote, callouts, a `data:` image, € and £, 4 pages) with BookStack's dompdf options and with two Rust options (Dec 5, 2026: dompdf 3.1.6, Chrome 158, `chromiumoxide` 0.9.1, `printpdf` 0.13.1):

| Renderer | Text vs dompdf (`pdftotext`) | Layout | Time |
| --- | --- | --- | --- |
| Chrome via `chromiumoxide` (recipe) | 99.9% (only the checkbox glyphs, which Chrome draws as form boxes) | Same structure; Chrome's default margins are smaller, the recipe sets dompdf's 1.2 cm | 40-170 ms per document once Chrome runs (dompdf: 168 ms) |
| `printpdf` HTML mode (pure Rust) | 99.1% | No `data:` images (only images passed by name), no checkboxes, table cells run together when copying text | 120-990 ms |

```toml
chromiumoxide = { version = "0.9", default-features = false }
futures = "0.3"
```

```rust
use chromiumoxide::cdp::browser_protocol::{emulation::SetScriptExecutionDisabledParams, page::PrintToPdfParams};
use chromiumoxide::{Browser, BrowserConfig};
use futures::StreamExt;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Start one headless Chrome when the app boots and share it: launching costs ~0.5 s, a render ~50-200 ms.
pub async fn launch_pdf_browser() -> Result<Browser, BoxError> {
    let config = BrowserConfig::builder()
        // dompdf's `enable_remote => false`: send every request to a dead proxy, loopback included.
        // chromiumoxide adds the leading "--" itself.
        .arg(("proxy-server", "127.0.0.1:9"))
        .arg(("proxy-bypass-list", "<-loopback>"))
        .build()?;
    let (browser, mut handler) = Browser::launch(config).await?;
    tokio::spawn(async move { while let Some(event) = handler.next().await { if event.is_err() { break; } } });
    Ok(browser)
}

/// dompdf's loadHTML() + render() + output(). The HTML is injected into about:blank, never loaded
/// from a file:// path or URL, so `<iframe src="file:///...">` can't pull local files into the PDF.
pub async fn html_to_pdf(browser: &Browser, html: &str) -> Result<Vec<u8>, BoxError> {
    let page = browser.new_page("about:blank").await?;
    page.execute(SetScriptExecutionDisabledParams::new(true)).await?; // dompdf's enable_javascript => false
    page.set_content(html).await?;
    let pdf = page.pdf(PrintToPdfParams {
        print_background: Some(true),
        generate_document_outline: Some(true), // knp-snappy's outline option: PDF bookmarks from headings
        paper_width: Some(8.27), // A4 in inches (Letter: 8.5 x 11)
        paper_height: Some(11.69),
        margin_top: Some(0.47), // dompdf's default 1.2 cm page margin
        margin_bottom: Some(0.47),
        margin_left: Some(0.47),
        margin_right: Some(0.47),
        ..Default::default()
    }).await;
    page.close().await?;
    Ok(pdf?)
}
```

Keep every line of the lockdown, each was tested:

- **Never load the HTML from a `file://` path** (e.g. `google-chrome --print-to-pdf file:///tmp/x.html`): an `<iframe>` or `<object>` in the page then copies any local file into the PDF (tested with a secret file). dompdf prevents this with `chroot`. A `data:` URL on the command line is safe but limited to ~128 KB by Linux's argument limit, which exports with embedded images exceed; `set_content` has no limit (a 2.7 MB page rendered, 1,180 pages).
- **The dead proxy is dompdf's `enable_remote => false`**: without it Chrome fetched the page's `<img>` and stylesheet URLs, which lets page content probe internal services. `chromiumoxide` adds the leading `--` to arguments itself; passing `"--proxy-server=.."` silently does nothing.
- **Scripts off** matches dompdf's `enable_javascript => false`.
- Chrome's sandbox stays on (no `.no_sandbox()`); add it only inside containers that can't run it.
- BookStack also allows an external command (`EXPORT_PDF_COMMAND`) and wkhtmltopdf: port the command option with `tokio::process::Command` and a timeout, keeping the same placeholders.
- Page breaks and fonts can differ from dompdf (Chrome supports far more CSS); compare a long export from both apps before cutover.

## `league/glide` recipe (verified on 2.3, inside a Laravel Rust app)

Ported Ping CRM's `ImagesController` (`/img/{path}?w=40&h=40&fit=crop`) into its Laravel Rust port, with a `#[laravel::test]` that uploads a JPEG with EXIF orientation 6 and checks the crop, `contain`, the cache file, the headers and the 404s. PHP Glide 2.3 and this handler gave the same sizes for all 9 cases compared (crop, contain and width-only on JPEG, PNG and an EXIF-rotated photo; Glide's `contain` enlarges small images, and so does `resize`), Dec 6, 2026. Dependencies as in the `intervention/image` recipe. Route: `route.get("/img/{*path}", images::show);` (PHP's `->where('path', '.*')`).

```rust
// Port of App\Http\Controllers\ImagesController (league/glide): resized images from the default disk.
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use laravel::prelude::*;
use laravel::storage::{self, NotFound};
use laravel::task;
use std::io::Cursor;

/// Glide's query parameters that Ping CRM uses (`?w=40&h=40&fit=crop`).
#[laravel::query]
pub struct GlideParams {
    pub w: Option<u32>,
    pub h: Option<u32>,
    pub fit: Option<String>,
}

/// PHP set no `max_image_size`, so `?w=20000&h=20000` made the server render a huge image. Cap it.
const MAX_SIDE: u32 = 2000;

/// larakiln: route:GET:/img/{path} (ImagesController@show)
pub async fn show(Params(path): Params<String>, Query(params): Query<GlideParams>) -> laravel::Result<Response> {
    // Flysystem rejected `..` in PHP; the wildcard is raw user input here.
    if path.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return Err(laravel::abort(404));
    }
    let (w, h) = (params.w.map(|w| w.clamp(1, MAX_SIDE)), params.h.map(|h| h.clamp(1, MAX_SIDE)));
    let crop = params.fit.as_deref().is_some_and(|fit| fit.starts_with("crop"));
    let ext = path.rsplit_once('.').map_or("jpg", |(_, ext)| ext);
    // Glide's cache_path_prefix; the extension lets storage::response set Content-Type.
    let cached = format!(
        ".glide-cache/{path}/{}x{}-{}.{ext}",
        w.map_or("auto".into(), |w| w.to_string()),
        h.map_or("auto".into(), |h| h.to_string()),
        if crop { "crop" } else { "contain" }
    );
    if !storage::exists(&cached).await? {
        let source = match storage::get(&path).await {
            Err(error) if error.is::<NotFound>() => return Err(laravel::abort(404)),
            source => source?,
        };
        let thumb = task::spawn_blocking(move || resize(&source, w, h, crop))
            .await?
            .map_err(|_| laravel::abort(404))?; // Glide answers an undecodable source with an error page too
        storage::put(&cached, thumb).await?;
    }
    // Glide: public, cached for a year. File responses already send Last-Modified and answer 304s.
    // ponytail: no Expires header; Cache-Control's max-age takes precedence over it in every current browser.
    Ok(storage::response(&cached)?.with_header("cache-control", "max-age=31536000, public").into_response())
}

/// Glide's defaults: EXIF auto-orientation, `crop` = centered cover, else `contain`, quality 90, same format.
fn resize(data: &[u8], w: Option<u32>, h: Option<u32>, crop: bool) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let reader = ImageReader::new(Cursor::new(data)).with_guessed_format()?;
    let format = reader.format().ok_or_else(|| std::io::Error::other("unknown image format"))?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut img = DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    let img = match (w, h) {
        (None, None) => img,
        _ if crop => img.resize_to_fill(w.or(h).unwrap(), h.or(w).unwrap(), FilterType::Triangle),
        _ => img.resize(w.unwrap_or(u32::MAX), h.unwrap_or(u32::MAX), FilterType::Triangle),
    };
    let mut out = Vec::new();
    match format {
        ImageFormat::Jpeg => {
            let rgb = img.to_rgb8();
            let mut enc = jpeg_encoder::Encoder::new(&mut out, 90);
            enc.set_sampling_factor(jpeg_encoder::SamplingFactor::R_4_2_0);
            enc.encode(&rgb, rgb.width() as u16, rgb.height() as u16, jpeg_encoder::ColorType::Rgb).map_err(std::io::Error::other)?;
        }
        ImageFormat::WebP => {
            let rgba = img.to_rgba8();
            out = webp::Encoder::from_rgba(&rgba, rgba.width(), rgba.height()).encode(90.0).to_vec();
        }
        ImageFormat::Png => img.write_with_encoder(PngEncoder::new_with_quality(&mut out, CompressionType::Best, PngFilter::Adaptive))?,
        other => img.write_to(&mut Cursor::new(&mut out), other)?,
    }
    Ok(out)
}
```

- **Keep the size cap.** Ping CRM sets no `max_image_size`, so the PHP app renders any `?w=20000&h=20000` anyone requests. Glide's `max_image_size` option maps to `MAX_SIDE`.
- **Keep the path check.** Flysystem rejects `..` in PHP; the wildcard parameter is raw input here (tested: `/img/users/../.env` is a 404).
- Glide signs URLs when the app sets a `sign_key` (`league/glide`'s `SignatureFactory`); Ping CRM doesn't. Port the signature check if the PHP app uses one, or anyone can request any size.
- Glide's cache files have no extension (an MD5 of the parameters); this cache uses `{w}x{h}-{fit}.{ext}` so `storage::response` sets `Content-Type`. Old PHP cache files are simply not reused: delete `.glide-cache` at cutover.

## `socialiteproviders/*` (docs + compile check)

Laravel Rust's social login (`social-login.md`) has Google, GitHub and Microsoft built in, and any OAuth 2.0 provider through `social::Driver` (state, PKCE and token exchange included). BookStack's five providers:

| Package | Rust side |
| --- | --- |
| `microsoft-azure` (`azure`) | Built-in `microsoft`. `AZURE_TENANT` → `MICROSOFT_TENANT`; add the `xms_edov` claim or Microsoft work emails count as unverified |
| `gitlab` | The docs' `GitLab` driver (`instance_uri` → `GITLAB_URL`) |
| `discord` | The docs' `Discord` driver |
| `okta` | `Okta` driver below: OpenID Connect userinfo on `{base_url}/oauth2/{auth_server_id/}v1` |
| `twitch` | `Twitch` driver below: Helix needs a `Client-ID` header |

Register each with `app.social().extend("okta", |config| Okta { .. })` in `src/app.rs`; Laravel then reads `OKTA_CLIENT_ID` / `OKTA_CLIENT_SECRET` (PHP's BookStack used `OKTA_APP_ID` / `OKTA_APP_SECRET`: rename them). Callback URLs change from PHP's own (`/login/service/{driver}/callback` in BookStack) to whatever routes the port registers: update them in each provider's console at cutover, or keep the PHP paths in the Rust routes.

```rust
// socialiteproviders/okta and socialiteproviders/twitch as Laravel Rust social drivers.
use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

/// socialiteproviders/okta: OpenID Connect on the customer's Okta domain (`OKTA_BASE_URL`),
/// optionally through a custom authorization server (`auth_server_id`).
pub struct Okta {
    pub base_url: String,
    pub auth_server_id: Option<String>,
}

impl Okta {
    fn server(&self) -> String {
        match &self.auth_server_id {
            Some(id) => format!("{}/oauth2/{id}/v1", self.base_url.trim_end_matches('/')),
            None => format!("{}/oauth2/v1", self.base_url.trim_end_matches('/')),
        }
    }
}

impl Driver for Okta {
    fn authorize_url(&self) -> String {
        format!("{}/authorize", self.server())
    }

    fn token_url(&self) -> String {
        format!("{}/token", self.server())
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens.user_info(format!("{}/userinfo", self.server())).await
    }
}

/// socialiteproviders/twitch: Helix's users API needs the app's client ID as a header too.
pub struct Twitch {
    pub client_id: String,
}

impl Driver for Twitch {
    fn authorize_url(&self) -> String {
        "https://id.twitch.tv/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://id.twitch.tv/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["user:read:email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let body: Value = client::get("https://api.twitch.tv/helix/users")
            .token(tokens.access_token())
            .header("client-id", &self.client_id)
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;
        let user = &body["data"][0];
        Ok(Profile {
            id: user["id"].as_str().unwrap_or_default().to_owned(),
            name: user["display_name"].as_str().map(str::to_owned),
            nickname: user["display_name"].as_str().map(str::to_owned),
            // Helix never says whether the address is verified: never link accounts by it.
            email: user["email"].as_str().map(|address| Email { address: address.to_owned(), verified: false }),
            avatar: user["profile_image_url"].as_str().map(str::to_owned),
            raw: user.clone(),
        })
    }
}
```

- **Only trust `verified` emails the provider vouches for.** Twitch's API doesn't say, so the driver marks emails unverified; account linking by email (`social-login.md`, "Linking existing accounts") then refuses them. An Okta or self-hosted GitLab admin decides what `email_verified` means on their server.
- Where users' social accounts live is app logic: BookStack keeps them in a `social_accounts` table, not the docs' `users.provider` columns. Port that table and its queries as they are.

## `pragmarx/google2fa` + `bacon/bacon-qr-code` recipe (verified on 9.1 / 3.1)

Ran BookStack's `TotpService` (google2fa 9.1 with SHA1, bacon-qr-code 3.1) against the code below: **80/80 codes** for 10 secrets (two 16-character secrets from older google2fa versions, eight of today's 32-character ones) at 8 timestamps, **100/100 accept/reject results** for codes 3 steps early to 3 steps late, and **identical `otpauth://` URLs** (with `&`, `+` and spaces in the app name and email). The QR codes decode back to the exact URL (Dec 6, 2026: `totp-rs` 6.0.0, `qrcode` 0.15.0).

```toml
totp-rs = { version = "6", features = ["gen_secret"] }
qrcode = { version = "0.15", default-features = false, features = ["svg"] }
```

```rust
// BookStack's TotpService (pragmarx/google2fa + bacon/bacon-qr-code) on totp-rs and qrcode.
use qrcode::{EcLevel, QrCode, render::svg};
use totp_rs::{Algorithm, Builder, Secret, Totp};

/// google2fa's defaults with BookStack's SHA1: 6 digits, 30-second steps, one step of skew either way.
fn totp(secret: &str) -> Option<Totp> {
    let secret = Secret::try_from_base32(secret).ok()?;
    let builder = Builder::new().with_algorithm(Algorithm::SHA1).with_digits(6).with_skew(1).with_step_duration(30);
    // Older google2fa versions generated 80-bit secrets; build() refuses anything under 128 bits.
    Some(builder.with_secret(secret).build_noncompliant())
}

/// `generateSecretKey()`: 160 random bits as 32 base32 characters, like google2fa 9.
pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

/// `verifyKey($secret, $code)`: the current, previous or next 30-second code.
/// Like PHP, a code can be used again within its window; record the matched step to stop replays.
pub fn verify_code(code: &str, secret: &str) -> bool {
    totp(secret).is_some_and(|totp| totp.check_current(code).is_some())
}

/// `getQRCodeUrl($appName, $email, $secret)`, byte for byte.
pub fn generate_url(app_name: &str, email: &str, secret: &str) -> String {
    format!(
        "otpauth://totp/{app}:{}?secret={secret}&issuer={app}&algorithm=SHA1&digits=6&period=30",
        rawurlencode(email),
        app = rawurlencode(app_name)
    )
}

/// PHP's rawurlencode: everything but RFC 3986 unreserved characters becomes %XX.
fn rawurlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// `generateQrCodeSvg($url)`: BookStack's 192 px, #206ea7 on white, error correction L.
pub fn generate_qr_code_svg(url: &str) -> String {
    let code = QrCode::with_error_correction_level(url, EcLevel::L).expect("an otpauth URL fits in a QR code");
    code.render::<svg::Color>()
        .min_dimensions(192, 192)
        .dark_color(svg::Color("#206ea7"))
        .light_color(svg::Color("#ffffff"))
        .build()
}
```

- **Existing secrets keep working** because the algorithm, digits, period and window match; users don't re-enrol. The base32 secrets in the database are read as they are.
- **Replay:** google2fa's `verifyKey` (what BookStack calls) accepts the same code again within its 90 seconds, and so does `check_current`. To match `verifyKeyNewer`, store the step `check_current` returns and reject steps at or below it.
- `totp-rs` 6 replaced 5.x's `TOTP::new(..)` with `Builder`; examples written for 5.x don't compile.
- The QR's SVG markup differs from bacon's; nothing should parse it, only display it.

## `league/oauth2-client` + `phpseclib/phpseclib`: BookStack's OIDC login (compile + claim test)

BookStack uses league's client for the authorization-code flow with PKCE S256, and phpseclib only to check the ID token's RS256 signature against the provider's JWKS. A `social::Driver` covers the flow. Laravel Rust's `Tokens::id_token()` decodes the token and matches `aud`, but skips the signature check. OpenID Connect Core 3.1.3.7 allows that because the token comes straight from the token endpoint over TLS, so phpseclib isn't needed. The driver below re-applies BookStack's other `OidcIdToken` checks: `iss`, a single `aud`, `azp`, `exp` and `iat` with 120 seconds of skew, and a `sub`. It also merges userinfo claims only when their `sub` matches. Its claim checks pass a unit test against those rules.

```rust
// league/oauth2-client + phpseclib (BookStack's OIDC login) as a Laravel Rust social driver.
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use serde_json::Value;

/// BookStack's `oidc` provider. Endpoints come from config (`OIDC_ISSUER`,
/// `OIDC_AUTH_ENDPOINT`, `OIDC_TOKEN_ENDPOINT`, optional `OIDC_USERINFO_ENDPOINT`).
// ponytail: no discovery at runtime; copy the endpoints from {issuer}/.well-known/openid-configuration.
pub struct Oidc {
    pub issuer: String,
    pub client_id: String,
    pub authorize_url: String,
    pub token_url: String,
    pub userinfo_url: Option<String>,
}

const SKEW: i64 = 120;

impl Oidc {
    /// OidcIdToken::validate's claim checks. Laravel's `id_token()` already matched `aud`.
    fn check(&self, claims: &Value) -> Result<(), social::Error> {
        let fail = |why: &str| Err(social::Error::Provider(format!("OIDC ID token rejected: {why}")));
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        if claims["iss"].as_str() != Some(self.issuer.as_str()) {
            return fail("issuer mismatch");
        }
        if claims["aud"].as_array().is_some_and(|aud| aud.len() != 1) {
            return fail("more than one audience");
        }
        if claims.get("azp").is_some_and(|azp| azp.as_str() != Some(self.client_id.as_str())) {
            return fail("authorized party is another client");
        }
        match claims["exp"].as_i64() {
            Some(exp) if now < exp + SKEW => {}
            Some(_) => return fail("expired"),
            None => return fail("no exp"),
        }
        match claims["iat"].as_i64() {
            Some(iat) if iat <= now + SKEW && iat >= now - 86_400 => {}
            _ => return fail("iat missing, in the future or older than a day"),
        }
        if claims["sub"].as_str().is_none_or(str::is_empty) {
            return fail("no sub");
        }
        Ok(())
    }
}

impl Driver for Oidc {
    fn authorize_url(&self) -> String {
        self.authorize_url.clone()
    }

    fn token_url(&self) -> String {
        self.token_url.clone()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let mut claims = tokens.id_token()?;
        self.check(&claims)?;
        // OidcUserinfoResponse: userinfo claims win, but only for the same subject.
        if let Some(url) = &self.userinfo_url {
            let info = tokens.user_info(url.clone()).await?;
            if info.id != claims["sub"].as_str().unwrap_or_default() {
                return Err(social::Error::Provider("OIDC userinfo is for another subject".into()));
            }
            if let (Some(base), Value::Object(extra)) = (claims.as_object_mut(), info.raw) {
                base.extend(extra);
            }
        }
        let text = |key: &str| claims[key].as_str().map(str::to_owned);
        Ok(Profile {
            id: claims["sub"].as_str().unwrap_or_default().to_owned(),
            name: text("name"),
            nickname: text("preferred_username"),
            email: text("email").map(|address| Email {
                address,
                verified: claims["email_verified"].as_bool().unwrap_or(false),
            }),
            avatar: text("picture"),
            raw: claims, // groups claim for BookStack's group sync lives here
        })
    }
}
```

Register it with `app.social().extend("oidc", |_config| Oidc { .. })`, reading the `OIDC_*` env values. Laravel reads `OIDC_CLIENT_ID` / `OIDC_CLIENT_SECRET`, the same names BookStack uses. Differences from PHP to tell the user about:

- **No runtime discovery.** BookStack fetches `{issuer}/.well-known/openid-configuration` and caches it for 15 minutes. The driver takes fixed endpoints, because a driver factory is synchronous and runs once at startup. Copy the endpoints from the discovery document at cutover.
- **No `id_token_hint` on logout.** `Tokens` doesn't expose the raw ID token, so BookStack's RP-initiated logout can't send it. Send `client_id` and `post_logout_redirect_uri` to the `end_session_endpoint` instead; Keycloak, Okta and Entra ID accept that. If the provider insists on `id_token_hint`, or the user wants the signature checked as PHP did, write the flow as plain routes. Use `laravel::http::client` for the token call, keep state and the PKCE verifier in the session, and verify with `jsonwebtoken`: `DecodingKey::from_rsa_components(n, e)` per JWKS key (filter `kty` RSA, `use` sig, `alg` RS256 as `OidcProviderSettings` does), then `Validation::new(Algorithm::RS256)` with the issuer and audience set. `jsonwebtoken` uses 60 seconds of `exp` leeway by default; set `leeway = 120` to match PHP.
- Group sync (`OIDC_USER_TO_GROUPS`) reads the groups claim from `Profile::raw`. Port it as app logic.

## `league/html-to-markdown` recipe (verified on 5.2, BookStack's converter set)

`htmd` 0.7 with handlers that copy BookStack's `HtmlToMarkdown` environment: callout paragraphs and draw.io blocks stay HTML, `summary`/`iframe` get a blank line after, checkboxes become `[x]`/`[ ]`, and tags league has no converter for stay HTML with their children converted. That includes tables, because BookStack registers no `TableConverter`. Inputs were BookStack's 7 test cases, 12 typical WYSIWYG pages and the 1,119 CommonMark spec HTML outputs, compared against PHP running BookStack's own class:

- BookStack's 7 tests: 7/7 identical.
- All inputs: 572/1,137 byte-identical, 848/1,137 render to the same HTML (comrak, GFM).
- Of the 289 that render differently, htmd's output renders back to the original HTML 175 times, league's 8 times (league leaves `foo ###` headings and `*` in URLs unescaped, among others). Translation mode `Faithful` scored lower; keep the default `Pure`.
- Among the WYSIWYG pages one differs: `<li><p>` items become a loose list (blank line between items) where league writes a tight one. Same text, but the rendered HTML keeps the `<p>`.

```rust
// BookStack's HtmlToMarkdown (league/html-to-markdown + custom converters) on htmd: `converter().convert(&html.replace("\r\n", "\n"))`.
use htmd::element_handler::{Element, HandlerResult, Handlers};
use htmd::options::{BulletListMarker, HrStyle, Options};
use htmd::HtmlToMarkdown;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('\'', "&#039;").replace('<', "&lt;").replace('>', "&gt;")
}

/// BookStack's HtmlToMarkdown: league/html-to-markdown with its custom converters.
pub fn converter() -> HtmlToMarkdown {
    HtmlToMarkdown::builder()
        .options(Options {
            bullet_list_marker: BulletListMarker::Dash,
            ul_bullet_spacing: 1,
            ol_number_spacing: 1,
            hr_style: HrStyle::Dashes,
                        ..Default::default()
        })
        // CustomParagraphConverter: callouts stay HTML.
        .add_handler(vec!["p"], |h: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            match el.node.attr("class").filter(|c| c.contains("callout")) {
                Some(class) => {
                    let inner = h.walk_children_content(el.node, el.context);
                    Some(format!("\n\n<p class=\"{}\">{}</p>\n\n", esc(&class), inner.trim()).into())
                }
                None => h.fallback(el),
            }
        })
        // CustomDivConverter + CustomImageConverter: draw.io blocks stay HTML.
        .add_handler(vec!["div"], |h: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            match el.node.attr("drawio-diagram") {
                Some(id) => {
                    let imgs: String = el.node.children().iter().filter(|n| n.tag_name() == Some("img")).map(|n| {
                        format!("<img src=\"{}\" alt=\"{}\"/>", esc(&n.attr("src").map(|s| s.to_string()).unwrap_or_default()), esc(&n.attr("alt").map(|s| s.to_string()).unwrap_or_default()))
                    }).collect();
                    Some(format!("\n\n<div drawio-diagram=\"{}\">{imgs}</div>\n\n", esc(&id)).into())
                }
                None => h.fallback(el),
            }
        })
        // SpacedTagFallbackConverter
        .add_handler(vec!["summary", "iframe"], |_: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            Some(format!("{}\n\n", el.node.html()).into())
        })
        // CheckboxConverter
        .add_handler(vec!["input"], |_: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            let checkbox = el.node.attr("type").is_some_and(|t| t.eq_ignore_ascii_case("checkbox"));
            checkbox.then(|| if el.node.attr("checked").is_some() { "[x] " } else { "[ ] " }.into())
        })
        // No TableConverter in BookStack's environment: tables stay HTML.
        .add_handler(vec!["table"], |_: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            Some(format!("\n\n{}\n\n", el.node.html()).into())
        })
        // Tags with no converter in BookStack's environment stay HTML (league's DefaultConverter),
        // their children still converted. Block ones get a blank line after.
        .add_handler(KEEP_INLINE.iter().chain(KEEP_BLOCK).copied().collect(), |h: &dyn Handlers, el: &Element| -> Option<HandlerResult> {
            let inner = h.walk_children_content(el.node, el.context);
            let gap = if KEEP_BLOCK.contains(&el.tag) { "\n\n" } else { "" };
            Some(format!("{}{}{}{gap}", el.node.opening_tag().unwrap_or_default(), inner, el.node.closing_tag().unwrap_or_default()).into())
        })
        .add_handler(vec!["hr"], |_: &dyn Handlers, _: &Element| -> Option<HandlerResult> { Some("\n\n---\n\n".into()) })
        .build()
}

const KEEP_INLINE: &[&str] = &["span", "sup", "sub", "u", "s", "del", "ins", "mark", "small", "kbd", "abbr", "cite", "q", "font"];
const KEEP_BLOCK: &[&str] = &["details", "figure", "figcaption", "section", "article", "header", "footer", "nav", "aside", "dl", "dt", "dd", "video", "audio", "center"];
```

BookStack uses it for Markdown exports and when a page switches from the WYSIWYG to the Markdown editor. Existing pages' stored `markdown` column is untouched; only new conversions can differ, as listed above. Tell the user that, and keep the PHP outputs for their own pages as fixtures if exact output matters.

## `ezyang/htmlpurifier` recipe (verified against BookStack's config, HTMLPurifier 4 + htmlpurifier-html5)

`ammonia` 4 (html5ever parser, allow-list) set up to match BookStack's `ConfiguredHtmlPurifier`. That covers the HTML5 elements plus `object`/`embed`/checkbox `input`, `drawio-diagram`, mention IDs, `target="_blank"`, `td`/`th` `align`, and BookStack's URL schemes. Three URI filters are rebuilt: `file:` allowed only on `a[href]`, iframes limited to `http(s)://` and `//`, and relative URLs made absolute against `APP_URL` with fragments left alone. Compared against PHP running BookStack's own class on 1,025 inputs (BookStack's filtering-test vectors, 25 extra XSS vectors, its allow-list cases, the WYSIWYG pages and the CommonMark spec HTML):

- **XSS:** 110 attack vectors, 0 dangerous outputs. A parser-based check looked for script-capable elements, `on*`/`srcdoc`/`formaction` attributes, `javascript:`/`vbscript:`/`data:` URLs and CSS `url()`/`expression()`; it flagged one false positive, shared by both sides. HTMLPurifier also had 0. ammonia's output is idempotent (1,025/1,025: cleaning it again changes nothing).
- **BookStack's tests:** 7/7 "must not filter" cases identical. 14/17 allow-list expectations identical. The other 3: an `<img>` whose only `src` was a blocked `file:` URL stays as an empty `<img alt="…">` (HTMLPurifier removes the element), and a URL in `srcset` gains a trailing slash.
- **Same DOM as HTMLPurifier:** 942/1,025. The rest are cosmetic or parser recovery: `color:red` not rewritten to `#FF0000`, no `alt` added from the file name, `<tbody>` inserted, URL escaping, `align="center"` kept as an attribute (HTMLPurifier rewrites it to `text-align`; browsers render both alike), malformed spec inputs recovered differently.
- **Real content difference:** unescaped tags named like SVG/MathML elements outside `<svg>`/`<math>` (`list<int>`, `<in>`) are dropped with their text. ammonia does this on purpose against mutation XSS. WYSIWYG HTML escapes `<`, so only raw HTML from Markdown pages hits it.
- **CSS:** ammonia filters property names but not values. The recipe drops any declaration containing `url(`, `expression`, a backslash or `javascript:`; HTMLPurifier validates every value instead.

```rust
// ezyang/htmlpurifier + xemlock/htmlpurifier-html5 (BookStack's ConfiguredHtmlPurifier) on ammonia.
// Build once at startup (e.g. in a OnceLock), then `purifier(&app_url).clean(&html).to_string()`.
use std::borrow::Cow;
use std::collections::HashSet;

use ammonia::{Builder, UrlRelative};
use url::Url;

/// BookStack's ConfiguredHtmlPurifier (HTMLPurifier + xemlock/htmlpurifier-html5) as ammonia.
pub fn purifier(app_url: &str) -> Builder<'static> {
    let base = Url::parse(app_url).expect("APP_URL");
    let mut b = Builder::default();
    b.add_tags(["iframe", "object", "embed", "input", "video", "audio", "source", "picture", "track", "section", "main"])
        .add_generic_attributes(["id", "class", "style", "dir", "contenteditable"])
        .add_tag_attributes("a", ["target", "data-mention-user-id", "name"])
        .add_tag_attributes("img", ["src", "alt", "width", "height", "srcset", "sizes"])
        .add_tag_attributes("iframe", ["src", "width", "height", "frameborder", "allowfullscreen", "name"])
        .add_tag_attributes("object", ["data", "type", "width", "height"])
        .add_tag_attributes("embed", ["src", "type", "width", "height"])
        .add_tag_attributes("input", ["checked", "disabled", "name", "readonly", "type", "value"])
        .add_tag_attributes("td", ["align", "colspan", "rowspan", "width", "height"])
        .add_tag_attributes("th", ["align", "colspan", "rowspan", "width", "height"])
        .add_tag_attributes("col", ["span", "width"])
        .add_tag_attributes("colgroup", ["span", "width"])
        .add_tag_attributes("table", ["border", "cellpadding", "cellspacing", "width", "summary"])
        .add_tag_attributes("div", ["drawio-diagram", "align"])
        // HTMLPurifier rewrites align="center" to style="text-align:center"; browsers render both alike.
        .add_tag_attributes("p", ["align"])
        .add_tag_attributes("h1", ["align"]).add_tag_attributes("h2", ["align"]).add_tag_attributes("h3", ["align"])
        .add_tag_attributes("h4", ["align"]).add_tag_attributes("h5", ["align"]).add_tag_attributes("h6", ["align"])
        .add_tag_attributes("ol", ["start", "reversed", "type"])
        .add_tag_attributes("li", ["value"])
        .add_tag_attributes("video", ["src", "controls", "width", "height", "poster"])
        .add_tag_attributes("audio", ["src", "controls"])
        .add_tag_attributes("source", ["src", "srcset", "type", "media"])
        .url_schemes(["http", "https", "mailto", "tel", "file", "sftp", "ftp", "nntp", "news"].into())
        .link_rel(None) // HTML.TargetNoopener/Noreferrer = false
        // CSS.AllowTricky set: HTMLPurifier's CSS properties plus display/visibility/overflow; no position.
        .filter_style_properties(HashSet::from([
            "color", "background", "background-color", "text-align", "text-decoration", "text-indent", "text-transform",
            "font", "font-family", "font-size", "font-style", "font-variant", "font-weight", "line-height", "letter-spacing",
            "word-spacing", "white-space", "vertical-align", "float", "clear", "width", "height", "min-width", "max-width",
            "min-height", "max-height", "margin", "margin-top", "margin-right", "margin-bottom", "margin-left", "padding",
            "padding-top", "padding-right", "padding-bottom", "padding-left", "border", "border-top", "border-right",
            "border-bottom", "border-left", "border-color", "border-style", "border-width", "border-collapse", "border-spacing",
            "border-radius", "list-style", "list-style-type", "list-style-position", "table-layout", "caption-side",
            "empty-cells", "display", "visibility", "overflow",
        ]))
        // URI.MakeAbsolute + UriEnsureScheme: relative and protocol-relative URLs resolve against APP_URL,
        // fragment-only links stay as they are.
        .url_relative(UrlRelative::Custom(Box::new(MakeAbsolute(base))))
        .attribute_filter(move |element, attribute, value| {
            let v = value.trim().to_ascii_lowercase();
            let file = v.starts_with("file:") || v.split(',').any(|c| c.trim().starts_with("file:"));
            match (element, attribute) {
                // UriLimitFileProtocolToAnchors
                (_, "src" | "srcset" | "data" | "poster") if file => None,
                // URI.SafeIframeRegexp
                ("iframe", "src") if !(v.starts_with("http://") || v.starts_with("https://") || v.starts_with("//")) => None,
                ("a", "target") => (v == "_blank").then_some(value.into()),
                ("input", "type") => (v == "checkbox").then_some(value.into()),
                (_, "contenteditable") => matches!(v.as_str(), "true" | "false").then_some(value.into()),
                (_, "data-mention-user-id" | "drawio-diagram") => v.parse::<u64>().is_ok().then_some(value.into()),
                ("td" | "th" | "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6", "align") => matches!(v.as_str(), "left" | "center" | "right").then_some(value.into()),
                // HTMLPurifier validates CSS values; ammonia only filters property names. Drop
                // declarations that can load or run anything.
                (_, "style") => Some(value.split(';').filter(|d| {
                    let d = d.to_ascii_lowercase();
                    !(d.contains("url(") || d.contains("expression") || d.contains('\\') || d.contains("javascript:"))
                }).collect::<Vec<_>>().join(";").into()),
                _ => Some(value.into()),
            }
        });
    b
}

struct MakeAbsolute(Url);

impl ammonia::UrlRelativeEvaluate<'static> for MakeAbsolute {
    fn evaluate<'u>(&self, url: &'u str) -> Option<Cow<'u, str>> {
        if url.starts_with('#') {
            return Some(url.into());
        }
        self.0.join(url).ok().map(|u| u.to_string().into())
    }
}
```

BookStack runs its own DOM filters (`j`, `h`, `f` in `APP_CONTENT_FILTERING`) before the allow-list. ammonia alone already removes what `j` and `h` target (scripts, `on*` attributes, `javascript:`/`data:` URLs, `meta`, `base`). `f` (forms) is app logic: port it, or leave `form`/`select`/`textarea`/`button` out of the allow-list as above. Other apps' purifier configs differ; port each one from its `HTML.Allowed`/`HTMLDefinition` code and run the app's own XSS tests against the port.

## `onelogin/php-saml` recipe (login verified on php-saml 4 / samael 0.0.22)

BookStack's `Saml2Service`: login redirect, ACS (`processResponse`), single logout, SP metadata. `samael` covers the security-critical part, checking the IdP's response, through libxmlsec1. Build needs `libxmlsec1-dev`, `pkg-config` and clang (bindgen); the runtime image needs `libxmlsec1` and `libxmlsec1-openssl`.

```toml
samael = { version = "0.0.22", features = ["xmlsec"] }
chrono = "0.4"
```

```rust
use samael::crypto::AllowedSignatureAlgorithm;
use samael::metadata::EntityDescriptor;
use samael::service_provider::{ServiceProvider, ServiceProviderBuilder};

/// Build once at startup from the IdP's metadata XML (BookStack's SAML2_IDP_* settings).
pub fn service_provider(idp_metadata: &str, entity_id: &str, acs_url: &str) -> Result<ServiceProvider, String> {
    let idp: EntityDescriptor = idp_metadata.parse().map_err(|e| format!("IdP metadata: {e}"))?;
    let sp = ServiceProviderBuilder::default()
        .entity_id(entity_id.to_string())
        .acs_url(acs_url.to_string())
        .idp_metadata(idp)
        .allowed_signature_algorithms(vec![
            AllowedSignatureAlgorithm::RsaSha256,
            AllowedSignatureAlgorithm::RsaSha512,
        ])
        .max_issue_delay(chrono::Duration::minutes(5))
        .build()
        .map_err(|e| e.to_string())?;
    // samael checks no signature at all when the metadata has no signing cert: refuse to start.
    if sp.idp_signing_certs().map_err(|e| e.to_string())?.is_none() {
        return Err("IdP metadata has no signing certificate".into());
    }
    Ok(sp)
}

/// ACS handler body: `saml_response` is the posted SAMLResponse, `request_id` the AuthnRequest ID
/// kept in the session (BookStack's saml2_request_id). Returns (NameID, attributes).
pub fn accept(sp: &ServiceProvider, saml_response: &str, request_id: &str)
    -> Result<(String, Vec<(String, Vec<String>)>), String> {
    let a = sp.parse_base64_response(saml_response, Some(&[request_id])).map_err(|e| e.to_string())?;
    let name_id = a.subject.as_ref().and_then(|s| s.name_id.as_ref()).map(|n| n.value.clone())
        .filter(|v| !v.is_empty()).ok_or("no NameID")?;
    let attrs = a.attribute_statements.iter().flatten().flat_map(|s| &s.attributes)
        .map(|at| (at.name.clone().unwrap_or_default(),
                   at.values.iter().filter_map(|v| v.value.clone()).collect()))
        .collect();
    Ok((name_id, attrs))
}
```

Then port `processLoginCallback` (user lookup or registration by NameID/email, `getUserGroups` group sync) as ordinary app code over the returned attributes.

**Verification (Dec 6, 2026).** BookStack's own php-saml 4 signed 15 responses with `Utils::addSign` and judged them in strict mode; samael judged the same files:

| Case | php-saml | samael |
|---|---|---|
| Response signed, assertion signed, both signed | accept | accept, same NameID |
| Unsigned; tampered after signing (response or assertion); signed with another key (response or assertion) | reject | reject |
| Expired; wrong audience | reject | reject |
| 4 signature-wrapping attacks (unsigned attacker assertion before/after/around the signed one, or the signed one hidden in `Extensions`) | reject ("must contain 1 assertion") | **accepts the genuine signed assertion** and ignores the attacker's; never returned the attacker's identity |
| NameID with an XML comment inside a signed value | accept, full text | reject |

samael accepted no forged identity in any case; where it differs it is either stricter, or returns only what the IdP actually signed. The recipe's own test (accept the signed response, reject unsigned, tampered, wrong key, expired, wrong audience, wrong request ID, and metadata without a signing cert) passes.

Notes:
- **No cert, no check.** Without a signing `KeyDescriptor` in the IdP metadata, samael parses responses without verifying anything. The recipe refuses to start instead.
- **Issue time.** samael rejects responses issued more than `max_issue_delay` ago (default 90 s); php-saml doesn't check this. The recipe uses 5 minutes; widen it if the IdP's clock drifts.
- **IdP-initiated login** (no request ID) is off by default, as in BookStack. Turn on `allow_idp_initiated` only if the PHP app accepted it.
- **Single logout:** see the next section.
- **SP metadata:** see "SP metadata" below; don't use samael's `sp.metadata()`.
- **Encrypted assertions** need the SP key in `.key(...)` (BookStack's `SAML2_SP_x509_KEY`); not tested.

### Single logout (verified Dec 6, 2026)

samael has `LogoutRequest`/`LogoutResponse` parsers but no logout flow, and its `UrlVerifier` is unusable for the SLS route: it decodes the query and re-encodes it before checking the signature, so ADFS's lowercase percent-encoding fails (exactly the case BookStack reads `$_SERVER['QUERY_STRING']` for), and it **panics** on an unsigned message, a `Signature` without `SigAlg`, or `SigAlg` = RSA-MGF1. Use this module instead: it checks the signature over the raw query, as php-saml does, and builds the outgoing messages. Extra dependencies: `flate2 = "1"`, `url = "2"`, `openssl = "0.10"` (all already in samael's tree).

```rust
use base64::{engine::general_purpose::STANDARD, Engine};
use openssl::{hash::MessageDigest, pkey::{PKey, Private}, sign::{Signer, Verifier}, x509::X509};
use samael::schema::{LogoutRequest, LogoutResponse};
use std::io::Read;
use url::form_urlencoded::{byte_serialize, parse};

pub struct Slo {
    pub sp_entity_id: String,
    pub sls_url: String,          // this app's /saml2/sls
    pub idp_entity_id: String,
    pub idp_slo_url: String,
    pub idp_cert: X509,
    pub sp_key: Option<PKey<Private>>, // BookStack signs only when SAML2_SP_x509 is set
    pub require_signature: bool,  // php-saml (BookStack) accepts unsigned logout messages
}

const SHA256: &str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256";
const SHA512: &str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512";
const SUCCESS: &str = "urn:oasis:names:tc:SAML:2.0:status:Success";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn enc(s: &str) -> String { byte_serialize(s.as_bytes()).collect() }
fn new_id() -> String {
    let mut b = [0u8; 16];
    openssl::rand::rand_bytes(&mut b).unwrap();
    format!("_{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

impl Slo {
    /// HTTP-Redirect binding check on the raw query string (`$_SERVER['QUERY_STRING']`), so the IdP's
    /// own percent-encoding (ADFS: lowercase) is what gets verified. Returns the inflated XML.
    fn verify(&self, raw_query: &str, key: &str) -> Result<String, String> {
        let raw = |k: &str| raw_query.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('='));
        let val = |k: &str| parse(raw_query.as_bytes()).find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
        let msg = raw(key).ok_or("missing message")?;
        match (raw("Signature"), val("SigAlg")) {
            (None, _) if !self.require_signature => {}
            (None, _) => return Err("unsigned".into()),
            (Some(_), None) => return Err("Signature without SigAlg".into()),
            (Some(_), Some(alg)) => {
                let md = match alg.as_str() {
                    SHA256 => MessageDigest::sha256(),
                    SHA512 => MessageDigest::sha512(),
                    _ => return Err(format!("SigAlg not allowed: {alg}")),
                };
                let mut signed = format!("{key}={msg}");
                if let Some(rs) = raw("RelayState") { signed += &format!("&RelayState={rs}"); }
                signed += &format!("&SigAlg={}", raw("SigAlg").unwrap());
                let sig = STANDARD.decode(val("Signature").unwrap()).map_err(|_| "bad Signature")?;
                let pk = self.idp_cert.public_key().map_err(|e| e.to_string())?;
                let mut v = Verifier::new(md, &pk).map_err(|e| e.to_string())?;
                v.update(signed.as_bytes()).map_err(|e| e.to_string())?;
                if !v.verify(&sig).unwrap_or(false) { return Err("signature invalid".into()); }
            }
        }
        let deflated = STANDARD.decode(val(key).unwrap()).map_err(|_| "bad base64")?;
        let mut xml = String::new();
        flate2::read::DeflateDecoder::new(&deflated[..]).take(1 << 20)
            .read_to_string(&mut xml).map_err(|_| "bad deflate")?;
        Ok(xml)
    }

    fn check_issuer_dest(&self, issuer: Option<&str>, dest: Option<&str>) -> Result<(), String> {
        if issuer.is_some_and(|i| i != self.idp_entity_id) { return Err("issuer mismatch".into()); }
        if dest.is_some_and(|d| d != self.sls_url) { return Err("destination mismatch".into()); }
        Ok(())
    }

    /// SLS with SAMLResponse: the IdP answering our logout request (`request_id` from the session).
    pub fn accept_response(&self, raw_query: &str, request_id: &str) -> Result<(), String> {
        let r: LogoutResponse = self.verify(raw_query, "SAMLResponse")?.parse().map_err(|e| format!("{e}"))?;
        self.check_issuer_dest(r.issuer.as_ref().and_then(|i| i.value.as_deref()), r.destination.as_deref())?;
        if r.in_response_to.as_deref() != Some(request_id) { return Err("InResponseTo mismatch".into()); }
        match r.status.as_ref().and_then(|s| s.status_code.value.as_deref()) {
            Some(SUCCESS) => Ok(()),
            s => Err(format!("status {s:?}")),
        }
    }

    /// SLS with SAMLRequest: IdP-initiated logout. Log the user out locally, then redirect to the
    /// returned URL. Returns (NameID, redirect URL).
    pub fn accept_request(&self, raw_query: &str) -> Result<(String, String), String> {
        let r: LogoutRequest = self.verify(raw_query, "SAMLRequest")?.parse().map_err(|e| format!("{e}"))?;
        self.check_issuer_dest(r.issuer.as_ref().and_then(|i| i.value.as_deref()), r.destination.as_deref())?;
        let name_id = r.name_id.map(|n| n.value).ok_or("no NameID")?;
        let relay = parse(raw_query.as_bytes()).find(|(n, _)| n == "RelayState").map(|(_, v)| v.into_owned());
        let xml = format!(
            r#"<samlp:LogoutResponse xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol" xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="{}" Version="2.0" IssueInstant="{}" Destination="{}" InResponseTo="{}"><saml:Issuer>{}</saml:Issuer><samlp:Status><samlp:StatusCode Value="{SUCCESS}"/></samlp:Status></samlp:LogoutResponse>"#,
            new_id(), now(), esc(&self.idp_slo_url), esc(r.id.as_deref().unwrap_or("")), esc(&self.sp_entity_id));
        Ok((name_id, self.redirect("SAMLResponse", &xml, relay.as_deref())))
    }

    /// Start SP logout (BookStack's `logout()`): returns (request ID to keep in the session, URL).
    pub fn logout_url(&self, name_id: &str, session_index: Option<&str>, relay: &str) -> (String, String) {
        let id = new_id();
        let si = session_index.map(|s| format!("<samlp:SessionIndex>{}</samlp:SessionIndex>", esc(s))).unwrap_or_default();
        let xml = format!(
            r#"<samlp:LogoutRequest xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol" xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="{id}" Version="2.0" IssueInstant="{}" Destination="{}"><saml:Issuer>{}</saml:Issuer><saml:NameID Format="urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress">{}</saml:NameID>{si}</samlp:LogoutRequest>"#,
            now(), esc(&self.idp_slo_url), esc(&self.sp_entity_id), esc(name_id));
        let url = self.redirect("SAMLRequest", &xml, Some(relay));
        (id, url)
    }

    fn redirect(&self, key: &str, xml: &str, relay: Option<&str>) -> String {
        let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut z, xml.as_bytes()).unwrap();
        let mut q = format!("{key}={}", enc(&STANDARD.encode(z.finish().unwrap())));
        if let Some(r) = relay { q += &format!("&RelayState={}", enc(r)); }
        if let Some(k) = &self.sp_key {
            q += &format!("&SigAlg={}", enc(SHA256));
            let mut s = Signer::new(MessageDigest::sha256(), k).unwrap();
            s.update(q.as_bytes()).unwrap();
            q += &format!("&Signature={}", enc(&STANDARD.encode(s.sign_to_vec().unwrap())));
        }
        format!("{}?{q}", self.idp_slo_url)
    }
}

fn now() -> String { chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string() }
```

Routes: `logout()` calls `logout_url` and keeps the returned ID in the session (BookStack's `saml2_logout_request_id`); `/saml2/sls` passes the raw query string to `accept_response` (with that ID) or `accept_request`, depending on whether it has `SAMLResponse` or `SAMLRequest`, then logs the user out locally. Load `idp_cert` from the same metadata as the login recipe.

| Case (IdP → SP, HTTP-Redirect) | php-saml `processSLO` | this module, BookStack defaults | `require_signature: true` | samael `UrlVerifier` |
|---|---|---|---|---|
| Signed response; signed response with lowercase percent-encoding (ADFS); signed IdP-initiated request | accept | accept | accept | lowercase: **wrong "bad signature"** |
| Unsigned response or request | accept | accept | reject | **panic** |
| Tampered body, tampered RelayState, tampered NameID, wrong key | reject | reject | reject | bad signature |
| Wrong `InResponseTo`, failed status, wrong issuer | reject | reject | reject | (signature only) |
| `Signature` without `SigAlg`; RSA-MGF1 `SigAlg` | reject | reject | reject | **panic** |
| RSA-SHA1 `SigAlg`, valid signature | accept | **reject** (allow-list is SHA-256/512) | reject | error |

14/15 match php-saml; the difference is the deliberate SHA-1 refusal (add SHA-1 to the match only if the IdP can't do better). Outgoing, php-saml acting as the IdP accepted the module's signed `LogoutRequest` (NameID and SessionIndex read back correctly) and its signed `LogoutResponse` to an IdP-initiated logout, and rejected a tampered one.

Notes:
- **Unsigned logout.** BookStack never sets `wantMessagesSigned`, so php-saml accepts unsigned logout messages; anyone can then log a user out by sending them a link. `require_signature: false` keeps that behaviour; set it to `true` when the IdP signs (most do).
- **samael's `LogoutRequest` parser** reads `SessionIndex` as an attribute, but it is a child element, so it always comes back `None`; BookStack ignores it on IdP-initiated logout, so the module doesn't need it.

### SP metadata (verified Dec 7, 2026)

samael's `sp.metadata()` is wrong for BookStack in 6 of 9 fields compared with php-saml's `getSPMetadata()`: single logout as HTTP-POST (BookStack and the module above use HTTP-Redirect, so an IdP that imports it would POST logout messages to a GET route), `WantAssertionsSigned="true"` and `AuthnRequestsSigned="false"` whatever the config, no `NameIDFormat`, no `cacheDuration`, and its encryption key labelled `use="signing"`. Serve this instead from `/saml2/metadata` (content type `application/xml`, as BookStack sends it):

```rust
/// BookStack's `/saml2/metadata` (php-saml `Settings::getSPMetadata`). samael's `sp.metadata()` declares
/// single logout as HTTP-POST, always `WantAssertionsSigned="true"` and `AuthnRequestsSigned="false"`,
/// no NameIDFormat, and labels its encryption key `use="signing"`.
/// `sp_cert_b64`: the SP certificate as base64 DER (BookStack's SAML2_SP_x509 without PEM header lines).
pub fn sp_metadata(entity_id: &str, acs_url: &str, sls_url: &str, sp_cert_b64: Option<&str>) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let valid_until = (chrono::Utc::now() + chrono::Duration::days(2)).format("%Y-%m-%dT%H:%M:%SZ");
    // php-saml adds an encryption key only with wantAssertionsEncrypted/wantNameIdEncrypted (BookStack: off).
    let keys: String = sp_cert_b64.map(|c| format!(
        r#"<md:KeyDescriptor use="signing"><ds:KeyInfo xmlns:ds="http://www.w3.org/2000/09/xmldsig#"><ds:X509Data><ds:X509Certificate>{c}</ds:X509Certificate></ds:X509Data></ds:KeyInfo></md:KeyDescriptor>"#)).unwrap_or_default();
    format!(
        r#"<?xml version="1.0"?>
<md:EntityDescriptor xmlns:md="urn:oasis:names:tc:SAML:2.0:metadata" validUntil="{valid_until}" cacheDuration="PT604800S" entityID="{}"><md:SPSSODescriptor AuthnRequestsSigned="{}" WantAssertionsSigned="false" protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">{keys}<md:SingleLogoutService Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect" Location="{}"/><md:NameIDFormat>urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress</md:NameIDFormat><md:AssertionConsumerService Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST" Location="{}" index="1"/></md:SPSSODescriptor></md:EntityDescriptor>"#,
        esc(entity_id), sp_cert_b64.is_some(), esc(sls_url), esc(acs_url))
}
```

Compared with php-saml run on BookStack's config, with and without `SAML2_SP_x509`: entity ID, ACS and SLS bindings and locations, NameIDFormat, `AuthnRequestsSigned`, `WantAssertionsSigned`, signing key, `validUntil` and `cacheDuration` all match, and php-saml's `validateMetadata` finds no schema errors. If the PHP app turns on `wantAssertionsEncrypted`, add a second `KeyDescriptor` with `use="encryption"`.

## `ssddanbrown/htmldiff` (no crate; port it by hand)

BookStack's revision diff (`Diff::excecute($old, $new)`, v2.0). The only Rust crates are `htmldiff` 0.1.0 and `html-diff` 0.0.6, both last released in 2018. `htmldiff` matched **0 of 12** cases: it drops the `diffmod`/`diffins`/`diffdel` classes BookStack's CSS colours, misses formatting-only changes, splits inserted phrases into one `<ins>` per word, and emits two opening tags (invalid HTML) when an attribute changes (Dec 6, 2026).

Port `vendor/ssddanbrown/htmldiff/src` (MIT, ~1,100 lines) to Rust and check it against these outputs from the PHP library; BookStack then runs the diff through its HTML filter, so port that step too:

| Old | New | PHP output |
| --- | --- | --- |
| `<p>The quick brown fox</p>` | `<p>The quick red fox</p>` | `<p>The quick <del class="diffmod">brown</del><ins class="diffmod">red</ins> fox</p>` |
| `<p>One</p>` | `<p>One</p><p>Two</p>` | `<p>One</p><p><ins class="diffins">Two</ins></p>` |
| `<p>One</p><p>Two</p>` | `<p>Two</p>` | `<p><del class="diffdel">One</del></p><p>Two</p>` |
| `<p>Make it bold</p>` | `<p>Make it <strong>bold</strong></p>` | `<p>Make it <strong><ins class="mod">bold</ins></strong></p>` |
| `<ul><li>A</li><li>B</li></ul>` | `<ul><li>A</li><li>B</li><li>C</li></ul>` | `<ul><li>A</li><li>B</li><li><ins class="diffins">C</ins></li></ul>` |
| `<table><tr><td>1</td><td>2</td></tr></table>` | `<table><tr><td>1</td><td>3</td></tr></table>` | `<table><tr><td>1</td><td><del class="diffmod">2</del><ins class="diffmod">3</ins></td></tr></table>` |
| `<p><img src="/a.png" alt="a"></p>` | `<p><img src="/b.png" alt="a"></p>` | `<p><del class="diffmod"><img src="/a.png" alt="a"></del><ins class="diffmod"><img src="/b.png" alt="a"></ins></p>` |
| `<p class="callout info">Note</p>` | `<p class="callout warning">Note</p>` | `<p class="callout warning">Note</p>` |
| `<h2 id="bkmrk-intro">Intro</h2><p>Text here, with punctuation!</p>` | `<h2 id="bkmrk-intro">Introduction</h2><p>Text here; with punctuation?</p>` | `<h2 id="bkmrk-intro"><del class="diffmod">Intro</del><ins class="diffmod">Introduction</ins></h2><p>Text <del class="diffmod">here,</del><ins class="diffmod">here;</ins> with <del class="diffmod">punctuation!</del><ins class="diffmod">punctuation?</ins></p>` |
| `(empty)` | `<p>New page</p>` | `<p><ins class="diffins">New page</ins></p>` |
| `<p>Price: 10 EUR</p>` | `<p>Price: 12 EUR</p>` | `<p>Price: <del class="diffmod">10</del><ins class="diffmod">12</ins> EUR</p>` |
| `<pre><code>let a = 1;\nlet b = 2;</code></pre>` | `<pre><code>let a = 1;\nlet b = 3;</code></pre>` | `<pre><code>let a = 1;\nlet b = <del class="diffmod">2;</del><ins class="diffmod">3;</ins></code></pre>` |

Unmapped packages seen in the corpus: none left outside the red rows above.
