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

/// Cantidad de rayos que se lanzan en abanico para formar el campo de visión.
const NUM_RAYS: usize = 5;

/// Amplitud del campo de visión (field of view), en radianes.
const FOV: f32 = PI / 3.0;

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

fn draw_cell(framebuffer: &mut Framebuffer, xo: usize, yo: usize, cell: char) {
    if cell == ' ' {
        return;
    }

    framebuffer.set_current_color(cell_color(cell));

    for x in xo..xo + BLOCK_SIZE {
        for y in yo..yo + BLOCK_SIZE {
            framebuffer.point(x, y);
        }
    }
}

fn render(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
    for (row, line) in maze.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            draw_cell(framebuffer, col * BLOCK_SIZE, row * BLOCK_SIZE, cell);
        }
    }

    framebuffer.set_current_color(0xFFFF00);
    
    let px = player.pos.x as usize;
    let py = player.pos.y as usize;

    for x in px.saturating_sub(3)..=px + 3 {
        for y in py.saturating_sub(3)..=py + 3 {
            framebuffer.point(x, y);
        }
    }

    // lanza un abanico de rayos centrado en la dirección de vista del jugador.
    // El campo de visión (FOV) se reparte de forma pareja entre los NUM_RAYS
    // rayos: el primero apunta a `a - FOV/2`, el último a `a + FOV/2` y el del
    // medio coincide con la dirección de vista.
    for i in 0..NUM_RAYS {
        let ray_fraction = i as f32 / (NUM_RAYS - 1) as f32; // de 0.0 a 1.0
        let angle = player.a - FOV / 2.0 + FOV * ray_fraction;
        cast_ray(framebuffer, maze, player, angle, BLOCK_SIZE, true);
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

    let mut show_minimap = false;
    let mut m_was_down = false;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        process_events(&window, &mut player, &maze, BLOCK_SIZE);

        let m_is_down = window.is_key_down(Key::M);
        if m_is_down && !m_was_down {
            show_minimap = !show_minimap;
        }
        m_was_down = m_is_down;

        // ¿el jugador llegó a la meta? Se traduce su posición en píxeles a la
        // celda que ocupa y se revisa si esa celda es la marca `g`.
        let i = player.pos.x as usize / BLOCK_SIZE;
        let j = player.pos.y as usize / BLOCK_SIZE;
        if maze.get(j).and_then(|row| row.get(i)) == Some(&'g') {
            println!("¡Meta alcanzada! Fin del juego.");
            break;
        }

        framebuffer.clear();

        if show_minimap {
            render(&mut framebuffer, &maze, &player);
        }else {
            render_3d(&mut framebuffer, &maze, &player);
        }

        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();

        std::thread::sleep(frame_delay);
    }
}
