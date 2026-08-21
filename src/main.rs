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

use nalgebra_glm::Vec2;

use crate::framebuffer::Framebuffer;
use crate::ghost::Ghost;
use crate::maze::{find_cell, load_maze, same_cell, Maze};
use crate::pantalla::{render_gameover_screen, render_success_screen, render_welcome_screen};
use crate::player::{process_events, Player};
use crate::render::{render_3d, render_minimap, render_sprite, render_sprite_frame, render_sprite_grid_frame, render_timer};
use crate::texture::Texture;
use crate::audio::AudioManager;

pub const BLOCK_SIZE: usize = 100;

const TIME_LIMIT: Duration = Duration::from_secs(120);

enum GameState {
    Welcome,
    Playing,
    Success,
    TimeUp,
    Caught,
}

/// Recarga el laberinto y arma el estado inicial
fn reset_game(maze_path: &str, block_size: usize) -> (Maze, Player, Ghost, Vec2, Vec<Vec2>, u32) {
    let (maze, player, pastillas) = load_maze(maze_path, block_size);
    let goal_pos = find_cell(&maze, block_size, 'g').unwrap_or(player.pos);
    let ghost = Ghost::new(goal_pos);
    let required_kills = 2 as u32;
    (maze, player, ghost, goal_pos, pastillas, required_kills)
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

    let pastilla_sprite = Texture::from_file("./assets/sprites/pastilla.png");
    let dead_ghost_sprite = Texture::from_file("./assets/sprites/deadghost_animado.png");
    let cereza_sprite = Texture::from_file("./assets/sprites/Cereza.png");
    let miss_pacman_sprite = Texture::from_file("./assets/sprites/MissPacman.png");
    let pacman_sprite = Texture::from_file("./assets/sprites/pacman.png");
    let musica_fondo = "./assets/sound/fondoTaylor.mpeg";
    let sound_bienvenida = "./assets/sound/Bienvenida.mp3";
    let sound_gameover = "./assets/sound/GameOver.mp3";
    let sound_success = "./assets/sound/exito.mp3";
    let sound_eat = "./assets/sound/eat.mp3";

    const PASTILLA_ANIM_FRAMES: usize = 4;
    const PASTILLA_ANIM_INTERVAL_MS: u128 = 150;
    let pastilla_anim_start = Instant::now();

    const CEREZA_BLINK_INTERVAL_MS: u128 = 400;
    let cereza_anim_start = Instant::now();

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);
    framebuffer.set_background_color(0x333355);

    let mut window = Window::new(
        "Maze Runner",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    let (mut maze, mut player, mut ghost, mut goal_pos, mut pastillas, mut required_kills) =
        reset_game("./maze.txt", BLOCK_SIZE);
    let mut kills: u32 = 0;
    let mut start_time = Instant::now();
    let mut success_enter_time = Instant::now();
    let mut state = GameState::Welcome;
    let app_start = Instant::now();

    audio_manager.play_sound_effect(sound_bienvenida);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame_start = Instant::now();

        framebuffer.clear();

        match state {
            GameState::Welcome => {
                render_welcome_screen(
                    &mut framebuffer,
                    &sprites[0..4],
                    &sprites[4],
                    &dead_ghost_sprite,
                    app_start.elapsed().as_secs_f32(),
                );
                if window.is_key_down(Key::Enter) {
                    let (m, p, g, gp, pl, rk) = reset_game("./maze.txt", BLOCK_SIZE);
                    maze = m;
                    player = p;
                    ghost = g;
                    goal_pos = gp;
                    pastillas = pl;
                    required_kills = rk;
                    kills = 0;
                    start_time = Instant::now();
                    state = GameState::Playing;
                    audio_manager.play_background_music(musica_fondo);
                }
            }
            GameState::Playing => {
                let remaining = TIME_LIMIT.saturating_sub(start_time.elapsed());

                if remaining.is_zero() {
                    state = GameState::TimeUp;
                    audio_manager.stop_music();
                    audio_manager.play_sound_effect(sound_gameover);
                    render_gameover_screen(&mut framebuffer, &gameover_sprites);
                } else {
                    process_events(&window, &mut player, &maze, BLOCK_SIZE);

                    //Si se comen una pastilla se quita del mapa
                    let before = pastillas.len();
                    pastillas.retain(|&p| !same_cell(BLOCK_SIZE, player.pos, p));
                    if pastillas.len() != before {
                        ghost.frighten();
                        audio_manager.play_sound_effect(sound_eat);
                    }

                    ghost.update(player.pos, &maze, BLOCK_SIZE);

                    // colisión jugador-fantasma
                    let mut caught = false;
                    if same_cell(BLOCK_SIZE, player.pos, ghost.pos) {
                        if ghost.is_frightened() {
                            audio_manager.play_sound_effect(sound_eat);
                            kills += 1;
                            ghost.respawn();
                        } else {
                            caught = true;
                        }
                    }

                    if caught {
                        state = GameState::Caught;
                        audio_manager.stop_music();
                        audio_manager.play_sound_effect(sound_gameover);
                        render_gameover_screen(&mut framebuffer, &gameover_sprites);
                    } else if kills >= required_kills && same_cell(BLOCK_SIZE, player.pos, goal_pos) {
                        state = GameState::Success;
                        success_enter_time = Instant::now();
                        audio_manager.stop_music();
                        audio_manager.play_sound_effect(sound_success);
                        render_success_screen(&mut framebuffer, &miss_pacman_sprite, &pacman_sprite, 0.0);
                    } else {
                        let depth_buffer =
                            render_3d(&mut framebuffer, &maze, &player, &wall_texture, &column_texture);

                        let pastilla_frame = ((pastilla_anim_start.elapsed().as_millis()
                            / PASTILLA_ANIM_INTERVAL_MS)
                            % PASTILLA_ANIM_FRAMES as u128) as usize;

                        for &pastilla_pos in &pastillas {
                            render_sprite_grid_frame(
                                &mut framebuffer,
                                &player,
                                pastilla_pos,
                                &pastilla_sprite,
                                &depth_buffer,
                                0.3,
                                pastilla_frame,
                                2,
                                2,
                            );
                        }

                        if ghost.is_frightened() {
                            render_sprite_frame(
                                &mut framebuffer,
                                &player,
                                ghost.pos,
                                &dead_ghost_sprite,
                                &depth_buffer,
                                0.6,
                                ghost.frightened_frame(),
                                2,
                            );
                        } else {
                            render_sprite(
                                &mut framebuffer,
                                &player,
                                ghost.pos,
                                &sprites[ghost.sprite_index],
                                &depth_buffer,
                                0.6,
                            );
                        }

                        if kills >= required_kills {
                            let cereza_frame = ((cereza_anim_start.elapsed().as_millis()
                                / CEREZA_BLINK_INTERVAL_MS)
                                % 2) as usize;
                            render_sprite_frame(
                                &mut framebuffer,
                                &player,
                                goal_pos,
                                &cereza_sprite,
                                &depth_buffer,
                                0.5,
                                cereza_frame,
                                2,
                            );
                        }
                        render_minimap(&mut framebuffer, &maze, &player, ghost.pos, &pastillas);
                        render_timer(&mut framebuffer, &maze, remaining);
                    }
                }
            }
            GameState::Success | GameState::TimeUp | GameState::Caught => {
                match state {
                    GameState::Success => render_success_screen(
                        &mut framebuffer,
                        &miss_pacman_sprite,
                        &pacman_sprite,
                        success_enter_time.elapsed().as_secs_f32(),
                    ),
                    _ => render_gameover_screen(&mut framebuffer, &gameover_sprites),
                }
                if window.is_key_down(Key::R) {
                    let (m, p, g, gp, pl, rk) = reset_game("./maze.txt", BLOCK_SIZE);
                    maze = m;
                    player = p;
                    ghost = g;
                    goal_pos = gp;
                    pastillas = pl;
                    required_kills = rk;
                    kills = 0;
                    start_time = Instant::now();
                    state = GameState::Playing;
                    audio_manager.play_background_music(musica_fondo);
                }
            }
        }

        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay.saturating_sub(frame_start.elapsed()));
    }
}
