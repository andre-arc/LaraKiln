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
| `intervention/image` | yellow | No drop-in crate: write the resize function with `image` (image-rs), `jpeg-encoder` and `webp`; recipe below. Resize, crop, EXIF orientation and encoding verified against BookStack's `ImageResizer`; drawing, text and watermarks aren't mapped |
| `league/commonmark` | yellow | `comrak` (kivikakk, gjtorikian): byte-identical HTML for the CommonMark core plus the table, task list and strikethrough extensions; recipe below. Custom renderers become `create_formatter!` overrides; other league extensions (autolink, footnotes, heading permalinks, front matter, smart punctuation, ...) aren't verified |
| `dompdf/dompdf`, `barryvdh/laravel-dompdf` | yellow | Headless Chrome driven by `chromiumoxide`; recipe below. Same text and layout as dompdf on BookStack's export HTML. The server needs Chrome or Chromium installed. `printpdf`'s HTML mode isn't ready (no `data:` images, no checkboxes) |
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

Unmapped packages seen in the corpus (candidates for future rows, each needs a verified crate and a spike): `league/glide-symfony`, `knplabs/knp-snappy`, `league/html-to-markdown`, `ezyang/htmlpurifier`, `bacon/bacon-qr-code`, `pragmarx/google2fa`, `onelogin/php-saml`, `league/oauth2-client`, `phpseclib/phpseclib`, `socialiteproviders/*`.
