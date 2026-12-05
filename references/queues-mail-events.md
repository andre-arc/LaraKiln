# Queues, mail, events, notifications, scheduling

Checked against the laravel-rust 0.1.4 and 0.2.0 docs (`queues.md`, `mail.md`, `events.md`, `notifications.md`, `scheduling.md`, `tasks.md`), and re-checked Dec 5, 2026 against `docs/` on GitHub's `0.x` branch (identical for these topics; every Rust API named below appears there). Rows marked **verified** were ported and tested on chirper-tdd or Chirper (Dec 2026); the rest is docs-only.

## Jobs and queues

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| `class ProcessPodcast implements ShouldQueue` | `#[derive(Queueable)] pub struct ProcessPodcast { .. }` + `#[job] impl ProcessPodcast { async fn handle(self) -> laravel::Result<()> }` | `use laravel::queue::{Queueable, job}`; any module (e.g. `src/jobs/`), auto-discovered |
| `handle(AudioProcessor $p)` DI | `handle(self, processor: Inject<AudioProcessor>)` | Also `Section<T>`, `&Attempt` |
| `SerializesModels` model property | model field (`pub podcast: Podcast`), also `Option<_>`/`Vec<_>` | Only the key is stored, model reloaded; relations are not, `load(..)` them |
| `$deleteWhenMissingModels` | default: job deleted when row is gone | `#[job(fail_when_missing_models)]` to fail instead |
| `ProcessPodcast::dispatch($p)` | `ProcessPodcast { podcast }.dispatch().await?` | Returns `JobId`; waits for open `db::transaction` to commit |
| `->onConnection('redis')->onQueue('x')->delay(now()->addMinutes(10))` | `.dispatch().on_connection("redis").on_queue("x").delay(10.minutes())` | `delay` takes span, `Timestamp`, `ZonedDateTime` |
| `public $queue = 'x'` | `#[job(queue = "x")]` | |
| `dispatchSync` | `.dispatch_sync().await?` | |
| `Bus::dispatch` many / `Queue::bulk` | `queue::bulk(jobs).on_queue("x").await?` | |
| `$tries`, `$backoff = [10, 60]`, `$timeout` | `#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 2.minutes())]` | Default tries is **1**, timeout 60s |
| `retryUntil()`, `$maxExceptions` | `#[job(retry_for = 1.hours(), max_errors = 3)]` | |
| `$this->release(30)` / `delete()` / `fail($e)` / `attempts()` | `attempt.release(30.seconds())` / `attempt.delete()` / `attempt.fail(error)` / `attempt.number()` via `&Attempt` | Take effect only when `handle` returns `Ok(())` |
| `failed(Throwable $e)` | `async fn failed(self, error: &laravel::Error) -> laravel::Result<()>` in the `#[job]` impl | Fresh instance from payload |
| Job `middleware()` | `fn middleware(&self) -> impl IntoMiddleware` returning `#[middleware]` fns; `MiddlewareGroup` to share | |
| `WithoutOverlapping` / `RateLimited` job middleware | write a `#[middleware]` around `cache::lock(..)` / `rate_limit` | No built-in equivalents documented |
| `Bus::chain([...])->catch(..)->dispatch()` | `queue::chain((a, b, c)).catch(Cb { .. }).await?` | Callback: `#[derive(Queueable)]` + `#[callback] impl { async fn catch(self, error: &laravel::Error) }`; `.then(job)` appends |
| `$this->prependToChain` / `appendToChain` | `attempt.prepend_to_chain(..)` / `attempt.append_to_chain(..)` | |
| `Bus::batch([...])->then()->catch()->finally()->name()->allowFailures()->dispatch()` | `queue::batch([..]).name("..").then(cb).catch(cb).finally(cb).allow_failures().await?` | Returns batch id; callbacks are `#[callback]` structs or fns |
| `$this->batch()->add(..)` / `cancel()` | `attempt.add_to_batch(..)` / `attempt.cancel_batch()`; `queue::cancel_batch(id)` | |
| `Bus::findBatch($id)` | `queue::find_batch(id).await?` → `Option<Batch>` | `Batch` is `Serialize` (`progress`, `total_jobs`, ..) |
| `ShouldBeUnique` / `ShouldBeUniqueUntilProcessing` | none; nearest is `#[job(debounce_for = .., max_wait = ..)]` + `fn debounce_id(&self)` | Debounce keeps the **latest** dispatch, not the first: semantics differ, review per job |
| `php artisan queue:work redis --queue=high,default --sleep=3 --max-jobs --max-time --stop-when-empty` | `laravel queue:work redis --queue=high,default ..` (same flags; `--stop-when-empty` verified on the database queue) | Extra `--concurrency=N`; prod binary: `./app queue:work` under systemd/Supervisor |
| `queue:restart`, `queue:pause`/`continue`, `queue:clear`, `queue:failed`, `queue:retry {id\|all}`, `queue:forget`, `queue:flush --hours`, `queue:retry-batch`, `queue:prune-batches` | same command names | Restart/pause need a shared cache store |
| `Queue::size()` | `queue::manager().sizes("database", "emails").await?` | `None` if driver can't count |
| `QUEUE_CONNECTION` = `database` / `redis` / `sqs` / `sync` / `null` | `database` / `redis` (feature `redis`) / `sqs` (feature `sqs`) / `cloud` / `sync` / `discard` | `DB_QUEUE_TABLE`, `DB_QUEUE`, `REDIS_QUEUE` env vars; Redis queue keys are not prefixed |
| `jobs` / `failed_jobs` / `job_batches` migrations | `laravel::queue::tables!();` in the jobs migration | Rust schema differs: `timestamp` columns, `failed_jobs.job_id` + `error`, new `job_batch_jobs` table; 0.2.0 indexes `jobs (queue, id)` |
| `Concurrency::run([fn () => .., fn () => ..])` | `task::try_join!(a, b)?` (or `task::join!` when nothing returns `Result`); pass the futures without `.await` | Same thread, interleaved on I/O; blocking work goes to `task::spawn_blocking` (`tasks.md`) |
| `defer(fn () => ..)` / `dispatch(fn () => ..)->afterResponse()` | `task::background(async move { ..; Ok(()) })?` | Not retried, lost if the process dies; use a queued job for anything that must happen (`tasks.md`) |
| `Queue::fake()` | `queue::fake()` → `assert_pushed::<J>()`, `assert_pushed_times`, `assert_pushed_where` | |

**Cutover rule: drain the PHP queue before switching workers.** The docs say nothing about reading PHP-pushed jobs. Rust resolves jobs by the name stored in the payload (the module path like `app::jobs::ProcessPodcast`, or `#[job(name = "..")]`) and deserializes fields with serde: a real Rust payload is JSON like `{"version":1,"job":"app::listeners::send_chirp_created_notifications","data":{"chirp":1}}` (seen on the database queue). PHP payloads hold `serialize()`d command objects, so Rust workers cannot run them. Stop PHP dispatching, run `php artisan queue:work --stop-when-empty`, and handle `failed_jobs` (retry or export them) in PHP. Then recreate the queue tables with the Rust migration and start `queue:work` on Rust. Do not point both workers at the same `jobs` table or Redis queue.

## Mail

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| `class OrderShipped extends Mailable` with `envelope()` subject + `content()` view | `#[derive(Mailable)] #[mail(subject = "Order #{order_id} has shipped", view = "mail.shipped")] pub struct OrderShipped { .. }` | View defaults to `resources/views/mail/order-shipped.html` (kebab of struct); public fields become view vars (must be `Serialize`) |
| `content(text: ..)` | `#[mail(text = "mail.shipped-text")]` | Otherwise a text part is generated from the HTML |
| `envelope(to/cc/bcc/replyTo)`, `attachments()` | `#[mail(to)]`, `#[mail(cc)]`, `#[mail(bcc)]`, `#[mail(reply_to)]`, `#[mail(attach)] pub pdf: Attachment` fields | |
| `build()` with tags, headers, `from()` | `impl Mailable for X { fn build(&self) -> laravel::Result<Message> }` | `Message::new().from().reply_to().subject().view().html().text().attach().embed().header().tag()` |
| `Mail::raw(..)` / one-off | `mail::to("..").send(Message::new().subject("..").text(".."))` | `Message` is a `Mailable` |
| Markdown mail (`markdown:`, `<x-mail::message>`, `<x-mail::button>`, `<x-mail::panel>`) | `{% extends "laravel::mail.message" %}` + `{% import "laravel::mail.components" as mail %}`; `mail.button(..)`, `mail.panel()`, `mail.table()`, `mail.subcopy()` | Blocks `content`, `subcopy`, `header`, `footer`, `head`; logo via `MAIL_LOGO_URL` |
| `Mail::to($user)->cc()->bcc()->send(new X)` | `mail::to(&user).cc("..").bcc("..").send(X { .. }).await?` | `impl From<&User> for Address` once; also takes `&str`, `(email, name)`, arrays |
| `Mail::to()->queue()` / `ShouldQueue` mailable / `->later()` | `mail::to(&u).queue(X { .. }).delay(10.minutes()).on_connection(..).on_queue(..).await?` | Rendered and encrypted at queue time, so content is fixed then |
| `Mail::mailer('ses')->to()` | `mail::mailer("ses").to(&u).send(..)` | |
| (no PHP equivalent) | `send_background(..)?` | In-process, no retry |
| `Attachment::fromPath` / `fromData` / `fromStorage` / `fromStorageDisk` | `Attachment::from_path` / `from_bytes` / `from_storage` / `from_storage_disk`; also `from_url`, `from_upload`; `.name()`, `.content_type()` | 25 MiB total; use storage attachments for large queued files |
| `$message->embed()` | `Message::embed("logo", Attachment::from_path(..))` + `cid:logo` | |
| `MAIL_MAILER` = `smtp` / `ses` / `log` / `resend` / `failover` / `postmark` / `mailgun` | `resend` (`RESEND_API_KEY`), `ses` (feature `ses`), `log` (default), `failover` | **No SMTP transport bundled**; others via `impl laravel::mail::Transport` + `app.mail().extend(..)` |
| `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | same env vars | Plus `MAIL_QUEUE_CONNECTION`, `MAIL_QUEUE` |
| `config/mail.php` extra mailers | `src/config/mail.rs` `#[config::section] fn mail(env)` with `Mail::from_env(env).add_mailer(..)` | |
| `Mail::fake()` | `mail::fake()` | |

## Model observers (verified)

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| `#[ObservedBy(ChirpObserver::class)]` / `Chirp::observe(..)` with `created()` | `#[listener] pub async fn notify_other_users(event: Event<Created<Chirp>>) -> laravel::Result<()>` in `src/listeners`; the model is `event.model` | Factories trigger it like PHP, so the PHP factory test ports as-is (verified) |
| `updated()` / `deleted()` | `Event<Updated<M>>` (with `event.changes`) / `Event<Deleted<M>>` | `#[listener(queued)]` can't take `Deleted` (docs) |
| `creating()` / `updating()` / `deleting()` | Model hooks (`models.md#hooks`) | Docs only |
| `saving`, `saved`, `retrieved`, `restored`, `forceDeleted` | No event; split `saving`/`saved` into the creating/updating or Created/Updated pair | No soft deletes, so no restore events |
| `use WithoutModelEvents` in a seeder | `#[seeder(without_events)]`; one-off: `.quietly()`, `delete_quietly()`, `model::without_events(async { .. })` | (verified: seeder test asserts nothing sent) |
| Observer sending a notification to everyone else | `notification::to(&others).queue(ChirpCreated { chirp }).await?` with `others = User::query().filter(User::id.ne(chirp.creator_id)).get().await?` | Reload with the relations the mail needs first (`.with(Chirp::creator)`): channel methods are sync (verified) |

## Events and listeners

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| Event class (`Dispatchable`) | `#[derive(Event)] pub struct OrderPlaced { .. }` in `src/events/` | Owned fields only; a model field works (verified: Chirper `ChirpCreated { chirp: Chirp }`) |
| Listener class `handle(OrderPlaced $e)` | `#[listener] pub async fn send_receipt(event: Event<OrderPlaced>) -> laravel::Result<()>` in `src/listeners/` | Auto-discovered; may take `Inject<T>`, `Section<T>` |
| `Event::listen(..)` in a provider | `.with_events(\|events, _config\| { events.listen(async \|event: Event<T>\| { .. }); })` in `src/app.rs` | Don't also `listen` a `#[listener]` fn (runs twice) |
| `OrderPlaced::dispatch(..)` / `event(new ..)` / `Event::dispatch` | `OrderPlaced { .. }.dispatch().await?` | Sequential; first error stops the rest. Inside a transaction, listeners run after commit (verified) |
| Model `$dispatchesEvents = ['created' => ChirpCreated::class]` | Dispatch the event right after `create!` (keeps the event class and its listeners), or listen to `Created<Chirp>` directly | Explicit dispatch skips factories and seeders; `Created<M>` doesn't (verified: Chirper) |
| `ShouldHandleEventsAfterCommit` | default behaviour | `#[listener(at_dispatch)]` to run inside the transaction |
| (no PHP equivalent) | `.dispatch_background()?` | In-memory, no retry |
| `implements ShouldQueue` listener + `$connection`, `$queue`, `$delay`, `$tries`, `$backoff` | `#[listener(queued, connection = "redis", queue = "emails", delay = 10.minutes(), tries = 3, backoff = 1.minutes())]` | Event must also derive `Queueable`. A model field is stored as its key (`{"chirp":1}`) and reloaded by the worker (verified: database queue + `queue:work`) |
| `shouldQueue()`, `failed()`, `middleware()` on a listener | unit struct + `#[listener(queued)] impl X { fn should_queue(e: &T), async fn handle(..), async fn failed(event, error), fn middleware(e: &T) }` | |
| `Event::fake()` | `event::fake()` | Stops queued listeners from being pushed too |
| `Queue::assertPushed(CallQueuedListener::class, ..)` | `queue::fake()` + `assert_pushed_where::<Queued<listener_fn>>(\|job\| job.chirp.message == "..")` | (verified) |
| Test one listener: `(new Listener)->handle($event)` | `app.listener(listener_fn, Event { .. }).await?` | Runs queued listeners inline (verified) |
| `event(new Registered($user))` → Breeze's `SendEmailVerificationNotification` | `verification.send_link(&user).await?` in the handler | No listener needed (verified) |

## Notifications

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| `class InvoicePaid extends Notification` + `via()` + `toMail()` | struct + `#[notification] impl InvoicePaid { fn mail(&self, user: &User) -> impl Mailable }` | Channel methods are sync; preload data (verified) |
| `toMail()` returning `(new MailMessage)->subject(..)->greeting(..)->line(..)->action('Go', url('/'))` | A `#[derive(Mailable)] #[mail(subject = "New Chirp from {creator}", view = "mail.chirp-created")]` struct; the view extends `laravel::mail.message`: `<h1>` for the greeting, `<p>` per line, `mail.button("Go", url)` | `url('/')` → `laravel::url::to("/")`; `Str::limit($s, 50)` → take 50 chars + `...` (verified) |
| `use Notifiable` on User | `impl ReceivesMail for User { fn mail_address(&self) -> Option<Address> }` plus `impl From<&User> for Address` (verification and reset mails need it) | (verified) |
| `toVonage()` / SMS | `fn sms(&self, u: &User) -> String` or `sms::Message` | See `sms.md` |
| `toSlack()` | `fn slack(&self, t: &Team) -> laravel::Result<slack::Message>` | See `slack.md` |
| `via($notifiable)` conditional | `fn channels(&self, u: &User, channels: &mut Selected<Self, User>) { channels.add(Mail); .. }` | Sync, can't query the DB |
| `routeNotificationForMail` / `ForVonage` / `ForSlack` | `impl ReceivesMail` (`mail_address`), `ReceivesSms` (`sms_number`), `ReceivesSlack` (`slack_route`) for the notifiable | `None` skips the channel |
| Custom channel class | `#[notification::channel(name = "..")] impl X { async fn send(route, msg) }` + `#[via(X)]` method + `impl Receives<X>` | |
| `$user->notify(..)` / `Notification::send($users, ..)` | `notification::to(&user).send(InvoicePaid { .. }).await?` | Slices/`Vec`/relations accepted |
| `implements ShouldQueue` notification | `notification::to(&u).queue(..).delay(..).on_queue(..).await?` | One job per notifiable × channel (verified) |
| `Notification::fake()` + `assertSentTo($user, X::class)` / `assertNotSentTo` | `notification::fake()` + `assert_sent_to_where::<X>(&user, \|sent\| sent.queued() && sent.mail().is_some_and(..))` / `assert_not_sent_to` | The fake renders the mail, so a broken view fails the test (verified) |
| `Notification::assertSentTo($user, VerifyEmail::class)` / `ResetPassword::class` | `mail::fake()` + `assert_queued_where::<VerificationEmail>(..)` / `ResetPasswordEmail`: these are mailables in Rust, not notifications | Read the link or token from `mail.queued::<VerificationEmail>()[0].mailable().url` (verified) |

## Scheduling

| PHP | Laravel Rust | Notes |
| --- | --- | --- |
| `Kernel::schedule()` / `routes/console.php` `Schedule::` | `#[schedule::tasks] fn schedule(schedule: &mut Schedule)` in `src/console/mod.rs` | Optional `config: &Config` 2nd arg |
| `Schedule::command('emails:send --force')->daily()` | `schedule.command("emails:send --force").daily()` | No shell; dynamic args via `.args([..])` |
| `Schedule::call(fn)` | `schedule.call(async_fn)` | Needs `.name("..")` with `without_overlapping`/`on_one_runner` |
| `Schedule::job(new X)` | `schedule.job(X).on_queue("..").on_connection("..")` | |
| `Schedule::exec('node ..')` | `schedule.exec("node").args([..])`; pipes via `schedule.shell("..")` | |
| `dailyAt`, `hourlyAt`, `twiceDaily`, `weeklyOn`, `monthlyOn`, `cron`, `everyFiveMinutes`, `weekdays`, `at`, `between`, `environments`, `when`, `skip` | `daily_at`, `hourly_at`, `twice_daily`, `weekly_on(Weekday::Monday, "08:00")`, `monthly_on`, `cron`, `every_five_minutes`, `weekdays`, `at`, `between`, `environments`, `when`, `skip` | **UTC only.** No `->timezone()`; use `when` + `in_tz` |
| `->withoutOverlapping()` / `withoutOverlapping(10)` | `.without_overlapping()` / `.without_overlapping_for(10.minutes())` | Shared cache (`schedule.use_cache("database")`) |
| `->onOneServer()` | `.on_one_runner()` | Shared cache |
| `->runInBackground()` | default (due tasks run concurrently); `.blocking()` to serialize | |
| `sendOutputTo` / `appendOutputTo` | `send_output_to` / `append_output_to` | |
| `before`, `after`, `onSuccess`, `onFailure` | `before`, `after`, `on_success`, `on_failure` | Hooks get `Event<TaskResult>` |
| cron `php artisan schedule:run` | `* * * * * cd /app && ./app schedule:run` | Local: `laravel schedule:work`; also `schedule:list`, `schedule:interrupt`, `schedule:clear-cache` |

## Unmapped → PORT-TODO

- **Notifications `database` channel** (`toDatabase`/`toArray`, `$user->notifications`, `unreadNotifications`, `markAsRead`): not in the docs. The existing `notifications` table and rows stay readable only if you map it yourself (e.g. a `#[model(table = "notifications")]`). Writing new rows needs a custom `#[notification::channel]`.
- **Notifications `broadcast` channel** (`toBroadcast`): not in the notifications docs.
- **Unique jobs** (`ShouldBeUnique`, `uniqueId`, `uniqueFor`): no equivalent. Debounce is the nearest, with different semantics.
- **Built-in job middleware** (`WithoutOverlapping`, `RateLimited`, `ThrottlesExceptions`, `Skip`): write a `#[middleware]` yourself.
- **Event subscribers** (`subscribe(Dispatcher $events)`): not documented. Split into separate `#[listener]` fns.
- **SMTP / Mailgun / Postmark / sendmail mailers**: write a custom `Transport`.
- **Scheduler `->timezone()`, `->evenInMaintenanceMode()`**: not documented (UTC only).
- **Mailable `locale()`, Markdown themes (`resources/views/vendor/mail`)**: not documented. Customize the layout as `mail.md#customizing-the-layout` describes.
- **Reading PHP-serialized jobs and PHP `failed_jobs` rows**: not supported. See the cutover rule above.
