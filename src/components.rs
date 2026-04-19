//Imports
use bevy::prelude::*;

//The Head of the Snake
#[derive(Component)]
pub struct SnakeHead;

//The Body of the Snake
#[derive(Component)]
pub struct SnakeSegment;

//The Food
#[derive(Component)]
pub struct Food;

//The Position of the Snake
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

//Background Tile
#[derive(Component)]
pub struct BackgroundTile;

//Direction of the Snake
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
