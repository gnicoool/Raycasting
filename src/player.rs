use minifb::{Key, MouseMode, Window};
use nalgebra_glm::Vec2;
use std::f32::consts::PI;
use crate::maze::{Maze, is_wall};

pub struct Player {
    pub pos: Vec2,
    pub a: f32,
    pub use_mouse: bool,
    pub y_was_down: bool,
}

pub fn process_events(window: &Window, player: &mut Player, maze: &Maze, block_size: usize, boosted: bool) {
    const MOVE_SPEED: f32 = 10.0;
    const BOOST_AMOUNT: f32 = 3.0;
    const ROTATION_SPEED: f32 = PI / 20.0;

    let move_speed = if boosted { MOVE_SPEED + BOOST_AMOUNT } else { MOVE_SPEED };

    let y_is_down = window.is_key_down(Key::Y);

    if y_is_down && !player.y_was_down {
        player.use_mouse = !player.use_mouse;
    }
    player.y_was_down = y_is_down;

    if player.use_mouse {
        const MAX_MOUSE_TURN: f32 = PI / 60.0;

        let (window_width, _window_height) = window.get_size();
        let center_x = window_width as f32 / 2.0;

        if let Some((mouse_x, _mouse_y)) = window.get_mouse_pos(MouseMode::Clamp) {
            //Se normaliza la posicion del mouse entre -1 a 1, como un joystick
            let offset = (mouse_x - center_x) / center_x;
            player.a += offset * MAX_MOUSE_TURN;
        }
    } else{
        if window.is_key_down(Key::A) {
            player.a -= ROTATION_SPEED;
        }

        if window.is_key_down(Key::D) {
            player.a += ROTATION_SPEED;
        }
    }

    if window.is_key_down(Key::W) {
        let new_pos = Vec2::new(
            player.pos.x + move_speed * player.a.cos(),
            player.pos.y + move_speed * player.a.sin()
        );
        if !is_wall(maze, block_size, new_pos) {
            player.pos = new_pos;
        }
    }

    if window.is_key_down(Key::S) {
        let new_pos = Vec2::new(
            player.pos.x - move_speed * player.a.cos(),
            player.pos.y - move_speed * player.a.sin()
        );
        if !is_wall(maze, block_size, new_pos) {
            player.pos = new_pos;
        }
    }
}
