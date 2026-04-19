//Imports
use bevy::prelude::*;
use crate::components::*;

//System to handle user input
pub fn keyboard_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Direction, With<SnakeHead>>,
){
    if let Ok(mut head_direction) = query.single_mut() {
        if keyboard_input.just_pressed(KeyCode::ArrowUp) && *head_direction != Direction::Down {
            *head_direction = Direction::Up;
        }
        if keyboard_input.just_pressed(KeyCode::ArrowDown) && *head_direction != Direction::Up {
            *head_direction = Direction::Down;
        }
        if keyboard_input.just_pressed(KeyCode::ArrowLeft) && *head_direction != Direction::Right {
            *head_direction = Direction::Left;
        }
        if keyboard_input.just_pressed(KeyCode::ArrowRight) && *head_direction != Direction::Left {
            *head_direction = Direction::Right;
        }
    }
}