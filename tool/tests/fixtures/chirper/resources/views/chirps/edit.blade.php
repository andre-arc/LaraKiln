@extends('layout')

@section('content')
    <form method="POST" action="{{ route('chirps.update', $chirp) }}">
        @csrf
        @method('patch')
        <textarea name="message">{{ old('message', $chirp->message) }}</textarea>
        @error('message')
            <p class="error">{{ $message }}</p>
        @enderror
        <button>Save</button>
        <a href="{{ route('chirps.index') }}">Cancel</a>
    </form>
@endsection
