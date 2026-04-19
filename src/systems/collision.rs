//Imports
use bevy::prelude::*;
use crate::components::*;
use crate::constants::*;


//Checks for collisions between the snake's head and its body or the game boundaries. If a collision is detected, all entities are despawned and a "Game Over" message is logged.
pub fn game_over_system(
    mut commands: Commands,
    head_query: Query<&Position, With<SnakeHead>>,
    segments_query: Query<&Position, With<SnakeSegment>>,
    mut next_state: ResMut<NextState<crate::game_state::GameState>>,
    all_entities: Query<Entity, Or<(With<SnakeHead>, With<SnakeSegment>, With<Food>)>>,
) {
    let Ok(head_pos) = head_query.single() else { return };

    let mut is_game_over = false;

    if head_pos.x < 0 
        || head_pos.y < 0 
        || head_pos.x >= GRID_WIDTH as i32 
        || head_pos.y >= GRID_HEIGHT as i32 
    {
        is_game_over = true;
    }

    for segment_pos in segments_query.iter() {
        if head_pos == segment_pos {
            is_game_over = true;
        }
    }

    if is_game_over {
        info!("Game Over!");
        next_state.set(crate::game_state::GameState::GameOver);
        for entity in all_entities.iter() {
            commands.entity(entity).despawn();
        }
    }
}