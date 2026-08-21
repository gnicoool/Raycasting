mod caster;
mod framebuffer;
mod ghost;
mod maze;
mod pantalla;
mod player;
mod render;
mod texture;
mod audio;

use std::time::{Duration, Instant};
use minifb::{Key, Window, WindowOptions};

use crate::framebuffer::Framebuffer;
use crate::ghost::Ghost;
use crate::maze::{find_cell, load_maze};
use crate::pantalla::{render_gameover_screen, render_success_screen, render_welcome_screen};
use crate::player::process_events;
use crate::render::{render_3d, render_minimap, render_sprite, render_timer};
use crate::texture::Texture;
use crate::audio::AudioManager;

pub const BLOCK_SIZE: usize = 100;

const TIME_LIMIT: Duration = Duration::from_secs(120);

enum GameState {
    Welcome,
    Playing,
    Success,
    TimeUp,
}

fn main() {
    let window_width = 1300;
    let window_height = 900;
    let framebuffer_width = 1300;
    let framebuffer_height = 900;
    let frame_delay = Duration::from_millis(30);

    let mut audio_manager = AudioManager::new();

    let wall_texture = Texture::from_file("./assets/textures/arcade.png");
    let column_texture = Texture::from_file("./assets/textures/column.png");

    let sprites = [
        Texture::from_file(ghost::GHOST_SPRITE_PATHS[0]),
        Texture::from_file(ghost::GHOST_SPRITE_PATHS[1]),
        Texture::from_file(ghost::GHOST_SPRITE_PATHS[2]),
        Texture::from_file(ghost::GHOST_SPRITE_PATHS[3]),
        Texture::from_file("./assets/sprites/pacman.png"),
        Texture::from_file("./assets/sprites/deadghost.png"),
        Texture::from_file("./assets/sprites/deadghost2.png"),
    ];

    let gameover_sprites = [
        Texture::from_file("./assets/sprites/deadghost.png"),
        Texture::from_file("./assets/sprites/deadghost2.png"),
    ];

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);
    framebuffer.set_background_color(0x333355);

    let mut window = Window::new(
        "Maze Runner",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    let (mut maze, mut player) = load_maze("./maze.txt", BLOCK_SIZE);
    let mut ghost = Ghost::new(find_cell(&maze, BLOCK_SIZE, 'g').unwrap_or(player.pos));
    let mut start_time = Instant::now();
    let mut state = GameState::Welcome;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame_start = Instant::now();

        framebuffer.clear();

        match state {
            GameState::Welcome => {
                render_welcome_screen(&mut framebuffer, &sprites);
                if window.is_key_down(Key::Enter) {
                    let (m, p) = load_maze("./maze.txt", BLOCK_SIZE);
                    ghost = Ghost::new(find_cell(&m, BLOCK_SIZE, 'g').unwrap_or(p.pos));
                    maze = m;
                    player = p;
                    start_time = Instant::now();
                    state = GameState::Playing;
                    audio_manager.play_background_music("assets/music/fondoTaylor.mpeg");
                }
            }
            GameState::Playing => {
                let remaining = TIME_LIMIT.saturating_sub(start_time.elapsed());

                if remaining.is_zero() {
                    println!("¡Se acabó el tiempo!");
                    state = GameState::TimeUp;
                    audio_manager.stop_music();
                    render_gameover_screen(&mut framebuffer, &gameover_sprites);
                } else {
                    process_events(&window, &mut player, &maze, BLOCK_SIZE);

                    // ¿el jugador llegó a la meta? Se traduce su posición en píxeles a la
                    // celda que ocupa y se revisa si esa celda es la marca `g`.
                    let i = player.pos.x as usize / BLOCK_SIZE;
                    let j = player.pos.y as usize / BLOCK_SIZE;
                    if maze.get(j).and_then(|row| row.get(i)) == Some(&'g') {
                        println!("¡Meta alcanzada!");
                        state = GameState::Success;
                        audio_manager.stop_music();
                        render_success_screen(&mut framebuffer, &sprites);
                    } else {
                        ghost.update(player.pos, &maze, BLOCK_SIZE);

                        let depth_buffer =
                            render_3d(&mut framebuffer, &maze, &player, &wall_texture, &column_texture);
                        render_sprite(
                            &mut framebuffer,
                            &player,
                            ghost.pos,
                            &sprites[ghost.sprite_index],
                            &depth_buffer,
                            0.6,
                        );
                        render_minimap(&mut framebuffer, &maze, &player, ghost.pos);
                        render_timer(&mut framebuffer, &maze, remaining);
                    }
                }
            }
            GameState::Success | GameState::TimeUp => {
                match state {
                    GameState::Success => render_success_screen(&mut framebuffer, &sprites),
                    _ => render_gameover_screen(&mut framebuffer, &gameover_sprites),
                }
                if window.is_key_down(Key::R) {
                    let (m, p) = load_maze("./maze.txt", BLOCK_SIZE);
                    ghost = Ghost::new(find_cell(&m, BLOCK_SIZE, 'g').unwrap_or(p.pos));
                    maze = m;
                    player = p;
                    start_time = Instant::now();
                    state = GameState::Playing;
                    audio_manager.play_background_music("assets/music/fondoTaylor.mpeg");
                }
            }
        }

        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay.saturating_sub(frame_start.elapsed()));
    }
}
