//Imports
use bevy::prelude::*;
use rand::Rng;
use crate::components::*;
use crate::constants::*;
use crate::events::GrowthEvent;
use crate::resources::SnakeSegments;

pub fn spawn_food(
    mut commands: Commands,
    food_query: Query<&Position, With<Food>>,
    occupied_positions: Query<&Position, Or<(With<SnakeHead>, With<SnakeSegment>)>>,
) {
    if !food_query.is_empty() { return; }

    let occupied: Vec<Position> = occupied_positions.iter().cloned().collect();

    let mut free_positions = Vec::new();
    for x in 0..GRID_WIDTH as i32 {
        for y in 0..GRID_HEIGHT as i32 {
            let pos = Position { x, y };
            if !occupied.contains(&pos) {
                free_positions.push(pos);
            }
        }
    }

    if free_positions.is_empty() {
        info!("Victory! The board is full.");
        return; 
    }
    let mut rng = rand::thread_rng();
    let random_index = rng.gen_range(0..free_positions.len());
    let spawn_pos = free_positions[random_index];

    commands.spawn((
        Sprite {
            color: Color::srgb(0.8, 0.2, 0.2), 
            ..default()
        },
        Transform::default(), 
        Food,
        spawn_pos,
    ));
}

pub fn food_collision(
    mut commands: Commands,
    mut growth_writer: MessageWriter<GrowthEvent>,
    food_query: Query<(Entity, &Position), With<Food>>,
    head_query: Query<&Position, With<SnakeHead>>,
    mut score: ResMut<crate::resources::Score>,
) {
    let Ok(head_pos) = head_query.single() else { return };

    for (food_entity, food_pos) in food_query.iter() {
        if head_pos == food_pos {
            commands.entity(food_entity).despawn();
            growth_writer.write(GrowthEvent);
            score.0 += 1;
            info!("Score: {}", score.0);
        }
    }
}

pub fn grow_snake(
    mut commands: Commands,
    mut growth_reader: MessageReader<GrowthEvent>,
    mut segments: ResMut<SnakeSegments>,
    positions: Query<&Position>,
) {
    for _ in growth_reader.read() {
        let last_segment = segments.0.last().unwrap();
        let last_pos = positions.get(*last_segment).unwrap();
        let new_segment = commands.spawn((
            Sprite {
                color: Color::srgb(0.4, 0.6, 0.4), // Darker green body
                ..default()
            },
            Transform::default(),
            SnakeSegment,
            *last_pos,
        )).id();
        segments.0.push(new_segment);
    }
}