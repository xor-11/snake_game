//Imports
use bevy::prelude::*;
use crate::components::*;
use crate::resources::*;
use crate::constants::{GRID_WIDTH, GRID_HEIGHT};

pub fn spawn_snake(mut commands: Commands, mut segments: ResMut<SnakeSegments>){
    segments.0.clear();
    let head_entity = commands.spawn((
        Sprite{
        color: Color::srgb(0.6,0.8,0.6), //Mint Green
        ..default()
        },
        Transform::default(),
        SnakeHead,
        Position{x:3,y:3},
        Direction::Right,
    
        )
    ).id();

    let tail_entity = commands.spawn((
        Sprite{
        color: Color::srgb(0.4,0.6,0.4), //Mint Green
        ..default()
        },
        Transform::default(),
        SnakeSegment,
        Position{x:2,y:3},
    
        )
    ).id();

    segments.0.push(head_entity);
    segments.0.push(tail_entity);
}


pub fn spawn_board(mut commands: Commands) {
    for x in 0..GRID_WIDTH {
        for y in 0..GRID_HEIGHT {
            let is_even = (x + y) % 2 == 0;
            let color = if is_even {
                Color::srgb(0.06, 0.06, 0.06) // Slightly lighter charcoal
            } else {
                Color::srgb(0.04, 0.04, 0.04) // Base background
            };

            commands.spawn((
                Sprite {
                    color,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, -1.0), 
                BackgroundTile,
                Position { x: x as i32, y: y as i32 },
            ));
        }
    }
}