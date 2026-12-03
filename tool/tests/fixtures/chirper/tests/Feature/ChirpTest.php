<?php

namespace Tests\Feature;

use App\Models\Chirp;
use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class ChirpTest extends TestCase
{
    use RefreshDatabase;

    public function test_guests_are_redirected_to_login(): void
    {
        $this->get('/chirps')->assertRedirect('/login');
    }

    public function test_index_lists_chirps_with_authors(): void
    {
        $chirp = Chirp::factory()->create(['message' => 'Hello Chirper']);

        $this->actingAs(User::factory()->create())
            ->get('/chirps')
            ->assertOk()
            ->assertSee('Hello Chirper')
            ->assertSee($chirp->user->name);
    }

    public function test_users_can_create_a_chirp(): void
    {
        $user = User::factory()->create();

        $this->actingAs($user)
            ->post('/chirps', ['message' => 'First chirp'])
            ->assertRedirect('/chirps');

        $this->assertDatabaseHas('chirps', ['user_id' => $user->id, 'message' => 'First chirp']);
    }

    public function test_message_is_required_and_max_255(): void
    {
        $user = User::factory()->create();

        $this->actingAs($user)->post('/chirps', ['message' => ''])->assertSessionHasErrors('message');
        $this->actingAs($user)->post('/chirps', ['message' => str_repeat('a', 256)])->assertSessionHasErrors('message');
        $this->assertDatabaseCount('chirps', 0);
    }

    public function test_owner_can_update_and_delete(): void
    {
        $chirp = Chirp::factory()->create();

        $this->actingAs($chirp->user)->get("/chirps/{$chirp->id}/edit")->assertOk();
        $this->actingAs($chirp->user)
            ->patch("/chirps/{$chirp->id}", ['message' => 'Edited'])
            ->assertRedirect('/chirps');
        $this->assertDatabaseHas('chirps', ['id' => $chirp->id, 'message' => 'Edited']);

        $this->actingAs($chirp->user)->delete("/chirps/{$chirp->id}")->assertRedirect('/chirps');
        $this->assertDatabaseMissing('chirps', ['id' => $chirp->id]);
    }

    public function test_others_cannot_edit_update_or_delete(): void
    {
        $chirp = Chirp::factory()->create(['message' => 'Mine']);
        $other = User::factory()->create();

        $this->actingAs($other)->get("/chirps/{$chirp->id}/edit")->assertForbidden();
        $this->actingAs($other)->patch("/chirps/{$chirp->id}", ['message' => 'Hacked'])->assertForbidden();
        $this->actingAs($other)->delete("/chirps/{$chirp->id}")->assertForbidden();
        $this->assertDatabaseHas('chirps', ['id' => $chirp->id, 'message' => 'Mine']);
    }
}
