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
| `@vite(['resources/css/app.css', 'resources/js/app.js'])` on a Breeze/Blade app | `{{ vite("resources/css/app.css", "resources/js/app.js") }}`, with the PHP app's `package.json`, `vite.config.js`, `postcss.config.js`, `tailwind.config.js` (content → `./resources/views/**/*.html`) and `resources/js` replacing the skeleton's React setup; the build script also copies `public/build/manifest.json` to `public/build/.vite/manifest.json`, where Laravel Rust reads it | Leaving out `app.js` drops Alpine: dropdowns and modals stop working, and no HTTP test notices (verified: chirper-tdd in Chrome) |
| `@inertia` / `@inertiaHead` (root view) | `{{ inertia }}` / `{{ inertia_head }}` in `resources/views/app.html` | The Rust skeleton ships this root view |
| `session('status')` | `session("status")` | |
| `{{ __('Save') }}`, `__("You're in")` | `{{ "Save" }}` | No lang files: the English text itself. Codegen does it |
| `@foreach ($chirps as $chirp)` over `->paginate()` | `{% for chirp in chirps.data %}` | A paginator renders as an object; rows are under `data`, links under `links` (verified: chirper-tdd) |
| `$errors->get('f')`, `$errors->updatePassword->get('f')` | `error("f")`, `error("f", form="updatePassword")` | The bag is the input struct's `form = ".."` (verified) |
| `<x-app-layout>` + `<x-slot name="header">` | `{% extends "layouts.app" %}` + `{% block header %}` / `{% block content %}` | Breeze's class layouts; codegen does it. The layout reads `user` from the page (no `Auth::user()` in templates) |
| `<x-input-label for="email" :value="__('Email')" />` | `{{ ui.input_label(value="Email", attrs={"for": "email"}) }}` | `@props` become keyword args, other attributes go in `attrs`. Needs `{% import "components" as ui %}` (codegen adds it) |
| `<x-primary-button class="ms-3">Log in</x-primary-button>` | `{% call ui.primary_button(attrs={"class": "ms-3"}) %}Log in{% endcall %}` | `$slot` is `caller()` |
| `<x-dropdown><x-slot name="trigger">..</x-slot>..</x-dropdown>` | `{% set trigger %}..{% endset %}{{ ui.dropdown(trigger, content) }}` | Named slots are arguments |
| `components/x.blade.php` with `@props` and `{{ $attributes->merge(['class' => '..']) }}` | `{% macro x(prop, attrs={}) %}<b {{ attributes(attrs).merge(class="..") }}>` in `resources/views/components.html` | Codegen writes the macros; `@php` blocks stay a PORT-TODO (verified on Breeze's 14 components) |

Unmapped → `PORT-TODO` (yellow): `@php`, custom directives, view composers, `@inject`, class components other than `*-layout`.

Template strings aren't compile-checked: a wrong `route("..")` only fails at render. Every view needs a rendering test.
