# Form requests and rules → input structs

| PHP | Rust |
| --- | --- |
| `$request->validate(['message' => 'required\|string\|max:255'])` | `#[laravel::input] struct NewChirp { #[validate(required, max_length(255))] message: String }` and `Valid(input): Valid<NewChirp>` as the **last** handler arg |
| `string` | the field type `String` |
| `max:255` (string) | `max_length(255)` |
| `FormRequest::authorize()` returning true | `#[validate(anyone)]` |
| Route behind `auth` | `#[validate(authenticated)]` |
| `Gate::authorize('update', $chirp)` before validating | `#[validate(authorize(ChirpPolicy::update, route("chirp")))]` on the input struct |
| Partial update (`sometimes`) | `Sometimes<T>` |

Every input struct must declare `anyone`, `authenticated` or `authorize(..)`, or it doesn't compile.
A failed validation redirects back with errors on web routes (same as PHP); tests use `.assert_invalid(&["field"])`.
Error message wording may differ from PHP's — the HTTP diff compares it.
