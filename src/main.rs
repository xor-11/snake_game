#[allow(unused,dead_code,unused_imports)]

//Modules
mod constants;
mod resources;
mod components;
mod events;
pub mod systems;
pub mod game_state;

//Imports
use bevy::prelude::*;
use bevy::window::{WindowResolution, Window};
use constants::*;
use resources::*;
// use components::*;
// use systems::spawner::*;
// use systems::collision::*;
use events::*;
use game_state::GameState;

//Main Function 
fn main()-> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Snake Game".to_string(),
                resolution: WindowResolution::new(800, 800),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .add_message::<GrowthEvent>()
        .insert_resource(ClearColor(BACKGROUND_COLOR))
        .insert_resource(SnakeTimer(Timer::from_seconds(0.15,TimerMode::Repeating)))
        .init_resource::<SnakeSegments>()
        .insert_resource(resources::Score(0))
        .init_state::<GameState>() // Initialize the State Machine
        
        // Startup Systems (Run Once)
        .add_systems(Startup, (
            setup_camera, 
            systems::spawner::spawn_board, // Spawns background
            systems::spawner::spawn_snake,
            systems::ui::setup_hud,        // Spawns Score
        ))
        
        // Playing Logic (Only runs when GameState == Playing)
        .add_systems(Update, (
            systems::input::keyboard_input,
            systems::movement::tick_movement,
            systems::food::spawn_food,
            systems::food::food_collision,
            systems::food::grow_snake,
            systems::collision::game_over_system,
        ).run_if(in_state(GameState::Playing)))
        
        // Universal Updates (Run every frame regardless of state)
        .add_systems(Update, (
            systems::grid::translate_positions,
            systems::ui::update_score_ui,
            systems::ui::scale_ui,
        ))

        // Game Over Systems
        .add_systems(OnEnter(GameState::GameOver), systems::ui::show_game_over)
        .add_systems(Update, systems::ui::restart_game.run_if(in_state(GameState::GameOver)))
        
        // State Exit: Respawn snake when leaving Game Over
        .add_systems(OnExit(GameState::GameOver), systems::spawner::spawn_snake)
        .run()

}

//Setup Camera
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);

}
