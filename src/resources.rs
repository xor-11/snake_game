// Imports
use bevy::prelude::*;

// Timer for the Snake's movement
#[derive(Resource)]
pub struct SnakeTimer(pub Timer);

// The Snake's segments
#[derive(Resource, Default)]
pub struct SnakeSegments(pub Vec<Entity>);

// The player's score
#[derive(Resource, Default)]
pub struct Score(pub u32);