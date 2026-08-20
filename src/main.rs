mod caster;
mod framebuffer;
mod maze;
mod player;

use minifb::{Key, Window, WindowOptions};
use std::f32::consts::PI;
use std::time::Duration;

use crate::caster::cast_ray;
use crate::framebuffer::Framebuffer;
use crate::maze::{load_maze, Maze};
use crate::player::{process_events, Player};

const BLOCK_SIZE: usize = 100;

/// Amplitud del campo de visión (field of view), en radianes.
const FOV: f32 = PI / 3.0;

const MINIMAP_CELL_SIZE: usize = 10;
const MINIMAP_MARGIN: usize = 20;

// Hace mas oscuro el color de la pared
fn shade(color: u32) -> u32 {
    let r = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = color & 0xFF;
    ((r / 2) << 16) | ((g / 2) << 8) | (b / 2)
}

fn cell_color(cell: char) -> u32 {
    match cell {
        '+' => 0x00FF00, // columnas
        '-' => 0x0000FF, // paredes horizontales
        '|' => 0x0000FF, // paredes verticales
        'g' | 'G' => 0x00FF00, // meta
        _ => 0xFFDDDD,   // cualquier otra cosa
    }
}

fn draw_cell(framebuffer: &mut Framebuffer, xo: usize, yo: usize, cell_size: usize, cell: char) {
    if cell == ' ' {
        return;
    }

    framebuffer.set_current_color(cell_color(cell));

    for x in xo..xo + cell_size {
        for y in yo..yo + cell_size {
            framebuffer.point(x, y);
        }
    }
}

/// Dibuja mapa encima del 3D en la esquina
fn render_minimap(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
    let rows = maze.len();
    let cols = maze.iter().map(|line| line.len()).max().unwrap_or(0);
    let map_width = cols * MINIMAP_CELL_SIZE;
    let map_height = rows * MINIMAP_CELL_SIZE;

    framebuffer.set_current_color(0x111111);
    for x in MINIMAP_MARGIN..MINIMAP_MARGIN + map_width {
        for y in MINIMAP_MARGIN..MINIMAP_MARGIN + map_height {
            framebuffer.point(x, y);
        }
    }

    for (row, line) in maze.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            let xo = MINIMAP_MARGIN + col * MINIMAP_CELL_SIZE;
            let yo = MINIMAP_MARGIN + row * MINIMAP_CELL_SIZE;
            draw_cell(framebuffer, xo, yo, MINIMAP_CELL_SIZE, cell);
        }
    }

    let scale = MINIMAP_CELL_SIZE as f32 / BLOCK_SIZE as f32;
    let player_x = MINIMAP_MARGIN + (player.pos.x * scale) as usize;
    let player_y = MINIMAP_MARGIN + (player.pos.y * scale) as usize;

    framebuffer.set_current_color(0xFFFF00);
    for x in player_x.saturating_sub(2)..=player_x + 2 {
        for y in player_y.saturating_sub(2)..=player_y + 2 {
            framebuffer.point(x, y);
        }
    }

    framebuffer.set_current_color(0xFFFFFF);
    let heading_len = (MINIMAP_CELL_SIZE * 2) as i32;
    for s in 0..heading_len {
        let x = (player_x as f32 + s as f32 * player.a.cos()) as usize;
        let y = (player_y as f32 + s as f32 * player.a.sin()) as usize;
        framebuffer.point(x, y);
    }
}

fn render_3d(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
    let w = framebuffer.width as f32;
    let h = framebuffer.height as f32;

    let horizonte = h / 2.0;
    let d_plano = (w / 2.0) / (FOV / 2.0).tan();
    let delta_b = FOV / (w - 1.0);

    for i in 0..framebuffer.width {
        // ángulo del rayo 
        let b_i = -FOV / 2.0 + delta_b * i as f32;
        let angle = player.a + b_i;

        let intersect = cast_ray(framebuffer, maze, player, angle, BLOCK_SIZE, false);

        let distancia_corregida = (intersect.distance * b_i.cos()).max(0.0001);

        let altura = BLOCK_SIZE as f32 / distancia_corregida * d_plano;

        let mut arriba = horizonte - altura / 2.0;
        let mut abajo = horizonte + altura / 2.0;
        arriba = arriba.max(0.0).min(h);
        abajo = abajo.max(0.0).min(h);

        // techo
        framebuffer.set_current_color(0x333355);
        for y in 0..arriba as usize {
            framebuffer.point(i, y);
        }

        // Se oscurece la pared si es una pared horizontal
        let mut color = cell_color(intersect.impact);
        if intersect.side == 1 {
            color = shade(color);
        }
        framebuffer.set_current_color(color);
        for y in arriba as usize..abajo as usize {
            framebuffer.point(i, y);
        }

        // piso
        framebuffer.set_current_color(0x000000);
        for y in abajo as usize..framebuffer.height {
            framebuffer.point(i, y);
        }
    }
}

fn main() {
    let window_width = 1300;
    let window_height = 900;
    let framebuffer_width = 1300;
    let framebuffer_height = 900;
    let frame_delay = Duration::from_millis(30);

    let (maze, mut player) = load_maze("./maze.txt", BLOCK_SIZE);

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);
    framebuffer.set_background_color(0x333355);

    let mut window = Window::new(
        "Maze Runner",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    while window.is_open() && !window.is_key_down(Key::Escape) {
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

        render_3d(&mut framebuffer, &maze, &player);

        render_minimap(&mut framebuffer, &maze, &player);
        
        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay);
    }
}
