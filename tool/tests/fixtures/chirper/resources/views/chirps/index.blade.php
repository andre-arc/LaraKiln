@extends('layout')

@section('content')
    <form method="POST" action="{{ route('chirps.store') }}">
        @csrf
        <textarea name="message" placeholder="What's on your mind?">{{ old('message') }}</textarea>
        @error('message')
            <p class="error">{{ $message }}</p>
        @enderror
        <button>Chirp</button>
    </form>

    <div class="chirps">
        @foreach ($chirps as $chirp)
            <div class="chirp">
                <span class="author">{{ $chirp->user->name }}</span>
                <small>{{ $chirp->created_at->format('j M Y, g:i a') }}</small>
                @unless ($chirp->created_at->eq($chirp->updated_at))
                    <small>&middot; edited</small>
                @endunless
                @if ($chirp->user->is(auth()->user()))
                    <a href="{{ route('chirps.edit', $chirp) }}">Edit</a>
                    <form method="POST" action="{{ route('chirps.destroy', $chirp) }}">
                        @csrf
                        @method('delete')
                        <button>Delete</button>
                    </form>
                @endif
                <p class="message">{{ $chirp->message }}</p>
            </div>
        @endforeach
    </div>
@endsection
