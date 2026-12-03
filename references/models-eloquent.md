# Eloquent → #[model]

| PHP | Rust |
| --- | --- |
| `class Chirp extends Model` | `#[model] pub struct Chirp { pub id: i64, pub user_id: i64, pub message: String, pub created_at: Timestamp, pub updated_at: Timestamp, .. }` |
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

Relations are never lazy: reading an unloaded one panics → 500 naming the fix (`add .with(Chirp::user)`). Use `.with(..)`, `is_loaded()`, `try_loaded()`.
PHP-written MariaDB timestamps read correctly into `Timestamp`.
