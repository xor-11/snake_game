//Imports
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::constants::*;
use crate::components::*;

//Grid System
pub fn translate_positions(
    window_query: Query<&Window, With<PrimaryWindow>>,
    mut q: Query<(&Position, &mut Transform, &mut Sprite, Has<BackgroundTile>)>,
) {
    let Ok(window) = window_query.single() else { return };

    let tile_width = window.width() / GRID_WIDTH as f32;
    let tile_height = window.height() / GRID_HEIGHT as f32;
    let tile_size = tile_width.min(tile_height);

    let grid_pixel_width = tile_size * GRID_WIDTH as f32;
    let grid_pixel_height = tile_size * GRID_HEIGHT as f32;
    let start_x = -(grid_pixel_width / 2.0);
    let start_y = -(grid_pixel_height / 2.0);

    for (pos, mut transform, mut sprite, is_background) in q.iter_mut() {
        let size = if is_background { tile_size } else { tile_size * 0.9 }; 
        sprite.custom_size = Some(Vec2::new(size, size));

        transform.translation.x = start_x + (pos.x as f32 * tile_size) + (tile_size / 2.0);
        transform.translation.y = start_y + (pos.y as f32 * tile_size) + (tile_size / 2.0);
    }
}