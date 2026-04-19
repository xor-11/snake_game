//Imports
use bevy::prelude::*;
use bevy::window::PrimaryWindow; 
use crate::resources::Score;
use crate::game_state::GameState;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct GameOverOverlay;

#[derive(Component)]
pub struct ScalableText(pub f32);

pub fn setup_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(20.0),
            ..default()
        },
        Text::new("SCORE: 0"),
        TextFont::default(), 
        TextColor(Color::WHITE),
        ScoreText,
        ScalableText(0.04), 
    ));
}

pub fn update_score_ui(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        for mut text in &mut query {
            text.0 = format!("SCORE: {}", score.0); 
        }
    }
}

pub fn show_game_over(mut commands: Commands) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        GameOverOverlay,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("GAME OVER"),
            TextFont::default(),
            TextColor(Color::srgb(0.8, 0.2, 0.2)),
            ScalableText(0.1), 
        ));
        parent.spawn((
            Text::new("Press SPACE to Restart"),
            TextFont::default(),
            TextColor(Color::WHITE),
            ScalableText(0.04), 
        ));
    });
}


pub fn restart_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut score: ResMut<Score>,
    mut commands: Commands,
    overlay_query: Query<Entity, With<GameOverOverlay>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        score.0 = 0;
        for entity in overlay_query.iter() {
            commands.entity(entity).despawn();
        }
        next_state.set(GameState::Playing);
    }
}


pub fn scale_ui(
    window_query: Query<&Window, With<PrimaryWindow>>,
    mut text_query: Query<(&mut TextFont, &ScalableText)>,
) {
    let Ok(window) = window_query.single() else { return };

    let min_dim = window.width().min(window.height());

    for (mut font, scalable) in text_query.iter_mut() {
        font.font_size = min_dim * scalable.0;
    }
}