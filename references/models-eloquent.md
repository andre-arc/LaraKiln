# Eloquent → #[model]

| PHP | Rust |
| --- | --- |
| `class Chirp extends Model` | `#[model] pub struct Chirp { pub id: u64, pub user_id: u64, pub message: String, pub created_at: Timestamp, pub updated_at: Timestamp, .. }` |
| `$table->id()`, `foreignId(..)` (UNSIGNED BIGINT) | `u64`: the skeleton's `User.id` is `u64` since Dec 2, 2026 (laravel/rust #129). Apps made before that have `i64`; a foreign key must match its key's type exactly or it won't compile. `increments()` stays `i32` (verified: Ping CRM) |
| `belongsTo(User::class)` | `#[belongs_to] pub user: BelongsTo<User>` (foreign key from field name + `_id`) |
| Non-default FK, e.g. Sanctum `tokenable_id` | `#[belongs_to(foreign_key = "tokenable_id")]` |
| Nullable FK | `BelongsTo<Option<User>>` |
| `$fillable` | not needed; writes are explicit `create!`/`update!` |
| `hidden` password / remember token | `#[serde(skip)]` |
| `'password' => 'hashed'` | `PasswordHash` |
| `'x' => 'encrypted'` / `'encrypted:array'` | `Encrypted<T>` (PHP payloads decrypt; verified) |
| Factory | `#[factory(Chirp)] pub struct ChirpFactory;` with `fn definition(fake: &mut Faker) -> impl IntoCreate<Chirp> { create!(Chirp { user: User::factory(), message: fake.sentence() }) }`, in the model file |
| `Chirp::factory()->for($user)->create([...])` | `create!(Chirp::factory() { user: &author, message: ".." }).await?` |
| Migration `foreignId('user_id')->constrained()->cascadeOnDelete()` | `table.foreign_id("user_id").constrained().cascade_on_delete()` |
| Table name | snake plural of struct, or `#[model(table = "..")]` |
| `use SoftDeletes` | **Not built in (0.1.4).** Keep the `deleted_at` column; list queries add `col("t.deleted_at").is_null()`, `?trashed=with` drops it, `only` uses `is_not_null()`; delete = `update!(m { deleted_at: Some(laravel::now()) })`, restore = `None::<Timestamp>`. Route binding already finds deleted rows (PHP's `withTrashed()` binding) (verified: Ping CRM) |
| `->paginate(10)->withQueryString()->through(fn ..)` | `.paginate(10).await?.with_query_string().map(\|m\| json!({..}))`; serializes with `data`, `links`, `current_page`… like PHP (verified: Ping CRM) |
| `scopeOrderByName` / `scopeFilter` | Inline the `order_by` / `filter` calls, or a `fn(db::Builder) -> db::Builder` helper; `filter(None)` is a no-op, so `Option<Condition>` maps `->when()` (verified: Ping CRM) |
| `orWhereHas('organization', fn ($q) => $q->where('name', 'like', ..))` | Look the related ids up first, then `Contact::organization_id.is_in(ids)` inside the `\|` group (verified: Ping CRM) |
| `getNameAttribute()` accessor | Compute it where the prop is built: `format!("{} {}", c.first_name, c.last_name)` (verified: Ping CRM) |
| `hasMany(Chirp::class, 'creator_id')` / `belongsTo(User::class)` on `creator` | `#[has_many(foreign_key = "creator_id")]` / `#[belongs_to] pub creator: BelongsTo<User>` (`creator_id` is derived) — codegen reads the key (verified: chirper-tdd) |
| Migration `foreignIdFor(User::class, 'creator_id')->constrained()` | `table.foreign_id("creator_id").references("users")` (`constrained()` would guess `creators`) (verified) |
| Factory state `past()` / `updated()` with `->state([..])` | `pub fn past(self) -> Self { self.state(\|c, fake\| { let at = fake.past(30.days()); c.created_at(at).updated_at(at) }) }` on the factory struct (verified) |
| `fake()->catchPhrase()` | `fake.sentence()` (no twin) |
| Model factory without a factory for a required `belongs_to` | Add `#[belongs_to]` + a small `XFactory`, or `create!` refuses to compile (verified: Ping CRM) |

Relations are never lazy: reading an unloaded one panics → 500 naming the fix (`add .with(Chirp::user)`). Use `.with(..)`, `is_loaded()`, `try_loaded()`.
PHP-written MariaDB timestamps read correctly into `Timestamp`.
From 0.2.0 a zero `Decimal` keeps its scale: `DECIMAL(10,2)` zero serializes as `"0.00"` (PHP's `decimal:2` cast also gives `"0.00"`; 0.1.x gave `"0"`).
