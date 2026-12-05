# Blade → Jinja (MiniJinja)

Verified on laravel-rust 0.1.4 (Chirper spike, Dec 2026). Views are `.html` files in `resources/views`; the name is the path with dots, e.g. `view("chirps.index", data! { .. })`.

| Blade | Jinja | Notes |
| --- | --- | --- |
| `@extends('layout')` | `{% extends "layout" %}` | |
| `@section('content') … @endsection` | `{% block content %} … {% endblock %}` | |
| `@yield('content')` | `{% block content %}{% endblock %}` | In the layout |
| `{{ $x }}` | `{{ x }}` | Auto-escaped in both |
| `{!! $x !!}` | `{{ x\|safe }}` | |
| `$chirp->user->name` | `chirp.user.name` | The relation must be eager-loaded in the handler, or the page 500s |
| `@foreach ($xs as $x) … @endforeach` | `{% for x in xs %} … {% endfor %}` | |
| `@if / @elseif / @else / @endif` | `{% if %} / {% elif %} / {% else %} / {% endif %}` | |
| `@unless (c) … @endunless` | `{% if not c %} … {% endif %}` | |
| `@csrf` | `{{ csrf_field() }}` | Web routes only |
| `@method('delete')` | `<input type="hidden" name="_method" value="DELETE">` | No helper; write the input |
| `old('f')`, `old('f', $default)` | `old("f")`, `old("f", default)` | Same semantics; never returns passwords |
| `@error('f') {{ $message }} @enderror` | `{% if error("f") %}{{ error("f") }}{% endif %}` | `errors` map also available |
| `route('chirps.index')` | `route("chirps::index")` | **Handler path, not route name.** Map PHP names via the inventory |
| `route('chirps.edit', $chirp)` | `route("chirps::edit", chirp)` | A model fills `{chirp}` with its `id` |
| `auth()->user()` in a view | Pass it from the handler, e.g. `current_user_id => user.id` | No auth helper found in templates |
| `@auth … @else … @endauth`, `@guest` | `{% if (auth_user is defined and auth_user is not none) %}` (`not (…)` for `@guest`) | The handler takes `auth: Auth<User>` and passes `auth_user => auth.user().await?`. Plain `Authenticated<User>` would turn guests away. Verified on Chirper's welcome page |
| `Route::has('login')` | `true` / `false` | The route list is known when porting, so codegen writes the constant |
| `$model->is($other)` | Compare ids: `chirp.user_id == current_user_id` | |
| `$date->format('j M Y, g:i a')` | `date\|date("%-d %b %Y, %-I:%M %P")` | strftime (jiff). UTC unless `tz=".."` — PHP used `APP_TIMEZONE`; check it |
| `$date->diffForHumans()` | `date\|for_humans` | |
| `$a->eq($b)` (Carbon) | `a == b` | Compares serialized timestamps |
| `url('/x')` | `url("/x")` | |
| `@include('partials.x')` | `{% include "partials.x" %}` | templates.md "Including views" |
| `@vite('resources/js/app.js')` | `{{ vite("resources/js/app.js") }}` | |
| `@inertia` / `@inertiaHead` (root view) | `{{ inertia }}` / `{{ inertia_head }}` in `resources/views/app.html` | The Rust skeleton ships this root view |
| `session('status')` | `session("status")` | |

Unmapped → `PORT-TODO` (yellow): `@php`, custom directives, view composers, `@inject`, components with slots (see templates.md "Components with macros").

Template strings aren't compile-checked: a wrong `route("..")` only fails at render. Every view needs a rendering test.
