mod caster;
mod framebuffer;
mod maze;
mod player;
mod render;
mod texture;

use std::time::{Duration, Instant};
use minifb::{Key, Window, WindowOptions};

use crate::framebuffer::Framebuffer;
use crate::maze::load_maze;
use crate::player::process_events;
use crate::render::{render_3d, render_end_screen, render_minimap, render_timer};
use crate::texture::Texture;

pub const BLOCK_SIZE: usize = 100;

const TIME_LIMIT: Duration = Duration::from_secs(60);

fn main() {
    let window_width = 1300;
    let window_height = 900;
    let framebuffer_width = 1300;
    let framebuffer_height = 900;
    let frame_delay = Duration::from_millis(30);

    let (maze, mut player) = load_maze("./maze.txt", BLOCK_SIZE);

    let wall_texture = Texture::from_file("./images/textures/arcade.png");
    let column_texture = Texture::from_file("./images/textures/column.png");
    let gameover_texture = Texture::from_file("./images/image.png");

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);
    framebuffer.set_background_color(0x333355);

    let mut window = Window::new(
        "Maze Runner",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    let start_time = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let remaining = TIME_LIMIT.saturating_sub(start_time.elapsed());
        if remaining.is_zero() {
            println!("¡Se acabó el tiempo!");
            while window.is_open() && !window.is_key_down(Key::Escape) {
                framebuffer.clear();
                render_end_screen(&mut framebuffer, &gameover_texture);
                window
                    .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
                    .unwrap();
                std::thread::sleep(frame_delay);
            }
            break;
        }

        process_events(&window, &mut player, &maze, BLOCK_SIZE);

        // ¿el jugador llegó a la meta? Se traduce su posición en píxeles a la
        // celda que ocupa y se revisa si esa celda es la marca `g`.
        let i = player.pos.x as usize / BLOCK_SIZE;
        let j = player.pos.y as usize / BLOCK_SIZE;
        if maze.get(j).and_then(|row| row.get(i)) == Some(&'g') {
            println!("¡Meta alcanzada! Fin del juego.");
            break;
        }

        framebuffer.clear();

        render_3d(&mut framebuffer, &maze, &player, &wall_texture, &column_texture);

        render_minimap(&mut framebuffer, &maze, &player);

        render_timer(&mut framebuffer, &maze, remaining);

        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay);
    }
}
