# Form requests and rules → input structs

| PHP | Rust |
| --- | --- |
| `$request->validate(['message' => 'required\|string\|max:255'])` | `#[laravel::input] struct NewChirp { #[validate(required, max_length(255))] message: String }` and `Valid(input): Valid<NewChirp>` as the **last** handler arg |
| `string` | the field type `String` |
| `Rule::exists('organizations', 'id')` | `#[validate(exists(Organization::id))]` on an `Option<i32>` (the field type must match the column) (verified: Ping CRM) |
| `Rule::exists(..)->where('account_id', Auth::user()->account_id)` | `exists(..)`'s `filter =` can't read the logged-in user: check it in the handler and `invalid!(organization_id => "The selected organization id is invalid.")` (verified: Ping CRM) |
| `Rule::unique('users')->ignore($user->id)` on `PUT /users/{user}` | `unique(User::email, ignore = route("user"))` (verified: Ping CRM) |
| `'photo' => ['nullable', 'image']` + `->store('users')` | `#[validate(image)] photo: Option<UploadedFile>`, then `file.store("users").await?` (filesystem.md) |
| `max:255` (string) | `max_length(255)` |
| `'unique:'.User::class` | `unique(User::email)` (the field's own column) — codegen joins the two tokens (verified: chirper-tdd) |
| `Rules\Password::defaults()` | `#[validate(password)]` on a `laravel::hash::Password` field (verified) |
| `'current_password'` | `#[validate(current_password)]` on a `Password` field (verified) |
| `Rule::unique(User::class)->ignore($this->user()->id)` | `unique(User::email, ignore = user)` (verified) |
| `lowercase` | `lowercase` (fails on upper case, like PHP); `#[transform(lowercase)]` would change the value instead |
| `$request->validateWithBag('userDeletion', [..])` | `#[validate(authenticated, form = "userDeletion")]`; tests use `.assert_invalid_in("userDeletion", &["password"])` (verified) |
| `FormRequest::authorize()` returning true | `#[validate(anyone)]` |
| Route behind `auth` | `#[validate(authenticated)]` |
| `Gate::authorize('update', $chirp)` before validating | `#[validate(authorize(ChirpPolicy::update, route("chirp")))]` on the input struct |
| Partial update (`sometimes`) | `Sometimes<T>` |

Every input struct must declare `anyone`, `authenticated` or `authorize(..)`, or it doesn't compile.
A failed validation redirects back with errors on web routes (same as PHP); tests use `.assert_invalid(&["field"])`.
Error message wording may differ from PHP's — the HTTP diff compares it.
