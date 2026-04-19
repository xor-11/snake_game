use bevy::prelude::*;

//Fired whenever the snake's head occupies the same coordinate as a food entity.
#[derive(Message)]
pub struct GrowthEvent;