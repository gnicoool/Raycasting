use minifb::{Key, Window};
use nalgebra_glm::Vec2;
use std::f32::consts::PI;
use crate::maze::Maze;

pub struct Player {
    pub pos: Vec2,
    pub a: f32,
}

//Verifica si la posicion es pared, false si es camino libre
pub fn is_wall(maze: &Maze, block_size: usize, pos: Vec2) -> bool {
    let x = pos.x as usize / block_size;
    let y = pos.y as usize / block_size;

    if y >= maze.len() || x >= maze[y].len() {
        return true;
    }

    maze[y][x] != ' '
}

pub fn process_events(window: &Window, player: &mut Player, maze: &Maze, block_size: usize) {
    const MOVE_SPEED: f32 = 10.0;
    const ROTATION_SPEED: f32 = PI / 20.0;

    if window.is_key_down(Key::A) {
        player.a -= ROTATION_SPEED;
    }

    if window.is_key_down(Key::D) {
        player.a += ROTATION_SPEED;
    }

    if window.is_key_down(Key::W) {
        let new_pos = Vec2::new(
            player.pos.x + MOVE_SPEED * player.a.cos(),
            player.pos.y + MOVE_SPEED * player.a.sin()
        );
        if !is_wall(maze, block_size, new_pos) {
            player.pos = new_pos;
        }
    }

    if window.is_key_down(Key::S) {
        let new_pos = Vec2::new(
            player.pos.x - MOVE_SPEED * player.a.cos(),
            player.pos.y - MOVE_SPEED * player.a.sin()
        );
        if !is_wall(maze, block_size, new_pos) {
            player.pos = new_pos;
        }
    }
}
