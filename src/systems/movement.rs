//Imports
use bevy::prelude::*;
use crate::components::*;
use crate::resources::*;

pub fn tick_movement(
    time: Res<Time>,
    mut timer: ResMut<SnakeTimer>,
    segments: Res<SnakeSegments>,
    mut positions: Query<&mut Position>,
    head: Query<&Direction, With<SnakeHead>>,
){
    if !timer.0.tick(time.delta()).just_finished(){
        return;
    }

    let Ok(direction) = head.single() else{ return };

    let segment_entities = &segments.0;

    for i in (1..segments.0.len()).rev() {
        if let Ok(prev_pos) = positions.get(segment_entities[i - 1]).cloned(){   
            if let Ok(mut current_pos) = positions.get_mut(segment_entities[i]) {
                    *current_pos = prev_pos;
            }
        }      
    }

    if let Ok(mut head_pos) = positions.get_mut(segment_entities[0]) {
        match direction {
            Direction::Up => head_pos.y += 1,
            Direction::Down => head_pos.y -= 1,
            Direction::Left => head_pos.x -= 1,
            Direction::Right => head_pos.x += 1,
        }
    }
}
