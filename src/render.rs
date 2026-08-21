use std::f32::consts::PI;
use std::time::Duration;
use nalgebra_glm::Vec2;

use crate::caster::cast_ray;
use crate::framebuffer::Framebuffer;
use crate::maze::Maze;
use crate::player::Player;
use crate::texture::Texture;
use crate::BLOCK_SIZE;

/// Amplitud del campo de visión (field of view), en radianes.
const FOV: f32 = PI / 3.0;

const MINIMAP_CELL_SIZE: usize = 10;
const MINIMAP_MARGIN: usize = 20;

const FONT_WIDTH: usize = 3;
const FONT_HEIGHT: usize = 5;
const FONT_SYMBOLS: [[u8; FONT_HEIGHT]; 11] = [
    [0b111, 0b101, 0b101, 0b101, 0b111], // 0
    [0b010, 0b110, 0b010, 0b010, 0b111], // 1
    [0b111, 0b001, 0b111, 0b100, 0b111], // 2
    [0b111, 0b001, 0b111, 0b001, 0b111], // 3
    [0b101, 0b101, 0b111, 0b001, 0b001], // 4
    [0b111, 0b100, 0b111, 0b001, 0b111], // 5
    [0b111, 0b100, 0b111, 0b101, 0b111], // 6
    [0b111, 0b001, 0b010, 0b010, 0b010], // 7
    [0b111, 0b101, 0b111, 0b101, 0b111], // 8
    [0b111, 0b101, 0b111, 0b001, 0b111], // 9
    [0b000, 0b010, 0b000, 0b010, 0b000], // :
];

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
pub fn render_minimap(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    player: &Player,
    ghost_pos: Vec2,
    pastillas: &[Vec2],
) {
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

    framebuffer.set_current_color(0x00FFFF);
    for &pastilla_pos in pastillas {
        let pastilla_x = MINIMAP_MARGIN + (pastilla_pos.x * scale) as usize;
        let pastilla_y = MINIMAP_MARGIN + (pastilla_pos.y * scale) as usize;
        for x in pastilla_x.saturating_sub(1)..=pastilla_x + 1 {
            for y in pastilla_y.saturating_sub(1)..=pastilla_y + 1 {
                framebuffer.point(x, y);
            }
        }
    }

    let ghost_x = MINIMAP_MARGIN + (ghost_pos.x * scale) as usize;
    let ghost_y = MINIMAP_MARGIN + (ghost_pos.y * scale) as usize;

    framebuffer.set_current_color(0xFF0000);
    for x in ghost_x.saturating_sub(2)..=ghost_x + 2 {
        for y in ghost_y.saturating_sub(2)..=ghost_y + 2 {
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

fn char_symbol(c: char) -> Option<[u8; FONT_HEIGHT]> {
    match c {
        '0'..='9' => Some(FONT_SYMBOLS[c as usize - '0' as usize]),
        ':' => Some(FONT_SYMBOLS[10]),
        _ => None,
    }
}

fn draw_char(framebuffer: &mut Framebuffer, xo: usize, yo: usize, scale: usize, c: char) {
    let Some(glyph) = char_symbol(c) else { return };

    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..FONT_WIDTH {
            if (bits >> (FONT_WIDTH - 1 - col)) & 1 == 0 {
                continue;
            }
            let px = xo + col * scale;
            let py = yo + row * scale;
            for dx in 0..scale {
                for dy in 0..scale {
                    framebuffer.point(px + dx, py + dy);
                }
            }
        }
    }
}

fn draw_text(framebuffer: &mut Framebuffer, xo: usize, yo: usize, scale: usize, text: &str, color: u32) {
    framebuffer.set_current_color(color);
    let advance = (FONT_WIDTH + 1) * scale;
    for (i, c) in text.chars().enumerate() {
        draw_char(framebuffer, xo + i * advance, yo, scale, c);
    }
}

/// Dibuja el tiempo restante debajo del minimapa
pub fn render_timer(framebuffer: &mut Framebuffer, maze: &Maze, remaining: Duration) {
    let rows = maze.len();
    let map_height = rows * MINIMAP_CELL_SIZE;
    let yo = MINIMAP_MARGIN + map_height + 10;

    let secs = remaining.as_secs();
    let minutes = secs / 60;
    let seconds = secs % 60;
    let text = format!("{:02}:{:02}", minutes, seconds);

    let color = if remaining <= Duration::from_secs(10) {
        0xFF0000
    } else {
        0xFFFFFF
    };

    draw_text(framebuffer, MINIMAP_MARGIN, yo, 4, &text, color);
}

fn texture_for_cell<'a>(cell: char, wall_texture: &'a Texture, column_texture: &'a Texture) -> Option<&'a Texture> {
    match cell {
        '+' => Some(column_texture),
        '-' | '|' => Some(wall_texture),
        _ => None,
    }
}

pub fn render_3d(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    player: &Player,
    wall_texture: &Texture,
    column_texture: &Texture,
) -> Vec<f32> {
    let w = framebuffer.width as f32;
    let h = framebuffer.height as f32;

    let horizonte = h / 2.0;
    let d_plano = (w / 2.0) / (FOV / 2.0).tan();
    let delta_b = FOV / (w - 1.0);

    let mut depth_buffer = vec![f32::MAX; framebuffer.width];

    for i in 0..framebuffer.width {
        // ángulo del rayo
        let b_i = -FOV / 2.0 + delta_b * i as f32;
        let angle = player.a + b_i;

        let intersect = cast_ray(framebuffer, maze, player, angle, BLOCK_SIZE, false);

        let distancia_corregida = (intersect.distance * b_i.cos()).max(0.0001);
        depth_buffer[i] = distancia_corregida;

        let altura = BLOCK_SIZE as f32 / distancia_corregida * d_plano;

        let techo_pared = horizonte - altura / 2.0;
        let piso_pared = horizonte + altura / 2.0;
        let altura_total = altura.max(1.0);

        let arriba = techo_pared.max(0.0).min(h);
        let abajo = piso_pared.max(0.0).min(h);

        // techo
        framebuffer.set_current_color(0x333355);
        for y in 0..arriba as usize {
            framebuffer.point(i, y);
        }

        let texture = texture_for_cell(intersect.impact, wall_texture, column_texture);

        for y in arriba as usize..abajo as usize {
            let mut color = match texture {
                Some(tex) => {
                    let tex_x = (intersect.hit_offset * tex.width as f32) as usize;
                    let ty_ratio = (y as f32 - techo_pared) / altura_total;
                    let tex_y = (ty_ratio * tex.height as f32) as usize;
                    tex.get_pixel(tex_x, tex_y)
                }
                None => cell_color(intersect.impact),
            };
            // Se oscurece la pared si es una pared horizontal, para dar profundidad
            if intersect.side == 1 {
                color = shade(color);
            }
            framebuffer.set_current_color(color);
            framebuffer.point(i, y);
        }

        // piso
        framebuffer.set_current_color(0x000000);
        for y in abajo as usize..framebuffer.height {
            framebuffer.point(i, y);
        }
    }

    depth_buffer
}

/// Dibuja sprite usa depth_buffer para no pintar el sprite en las columnas donde hay pared
pub fn render_sprite(
    framebuffer: &mut Framebuffer,
    player: &Player,
    sprite_pos: Vec2,
    texture: &Texture,
    depth_buffer: &[f32],
    scale: f32,
) {
    render_sprite_grid_frame(framebuffer, player, sprite_pos, texture, depth_buffer, scale, 0, 1, 1);
}

/// Igual que `render_sprite` pero permite elegir un cuadro de una spritesheet
/// apilada verticalmente (frame_count cuadros de igual alto).
pub fn render_sprite_frame(
    framebuffer: &mut Framebuffer,
    player: &Player,
    sprite_pos: Vec2,
    texture: &Texture,
    depth_buffer: &[f32],
    scale: f32,
    frame_index: usize,
    frame_count: usize,
) {
    render_sprite_grid_frame(framebuffer, player, sprite_pos, texture, depth_buffer, scale, frame_index, 1, frame_count);
}

/// Igual que `render_sprite` pero permite elegir un cuadro de una spritesheet
/// organizada en una grilla de `cols` x `rows` cuadros de igual tamaño,
/// numerados por fila de izquierda a derecha y de arriba hacia abajo
/// (0 = arriba-izq, 1 = arriba-der, cols = siguiente fila, ...).
pub fn render_sprite_grid_frame(
    framebuffer: &mut Framebuffer,
    player: &Player,
    sprite_pos: Vec2,
    texture: &Texture,
    depth_buffer: &[f32],
    scale: f32,
    frame_index: usize,
    cols: usize,
    rows: usize,
) {
    let w = framebuffer.width as f32;
    let h = framebuffer.height as f32;

    let horizonte = h / 2.0;
    let d_plano = (w / 2.0) / (FOV / 2.0).tan();
    let delta_b = FOV / (w - 1.0);

    let dx = sprite_pos.x - player.pos.x;
    let dy = sprite_pos.y - player.pos.y;
    let distance = (dx * dx + dy * dy).sqrt();

    if distance < 1.0 {
        return;
    }

    // ángulo del sprite relativo a hacia dónde mira el jugador
    let mut angle_diff = dy.atan2(dx) - player.a;
    while angle_diff > PI {
        angle_diff -= 2.0 * PI;
    }
    while angle_diff < -PI {
        angle_diff += 2.0 * PI;
    }

    if angle_diff.abs() > FOV / 2.0 + 0.3 {
        return;
    }

    let corrected_distance = (distance * angle_diff.cos()).max(0.0001);
    let sprite_size = BLOCK_SIZE as f32 / corrected_distance * d_plano * scale;

    let screen_x = (angle_diff + FOV / 2.0) / delta_b;

    let left = (screen_x - sprite_size / 2.0).max(0.0) as usize;
    let right = (screen_x + sprite_size / 2.0).min(w - 1.0) as usize;
    let top = (horizonte - sprite_size / 2.0).max(0.0) as usize;
    let bottom = (horizonte + sprite_size / 2.0).min(h - 1.0) as usize;

    let cols = cols.max(1);
    let rows = rows.max(1);
    let frame_count = cols * rows;
    let frame_index = frame_index.min(frame_count.saturating_sub(1));
    let frame_col = frame_index % cols;
    let frame_row = frame_index / cols;

    let frame_width = texture.width / cols;
    let frame_height = texture.height / rows;
    let x_offset = frame_col * frame_width;
    let y_offset = frame_row * frame_height;

    for x in left..=right.min(framebuffer.width.saturating_sub(1)) {
        if corrected_distance >= depth_buffer[x] {
            continue;
        }

        let tex_x_local = (((x as f32 - (screen_x - sprite_size / 2.0)) / sprite_size)
            * frame_width as f32) as usize;
        let tex_x = x_offset + tex_x_local.min(frame_width.saturating_sub(1));

        for y in top..=bottom.min(framebuffer.height.saturating_sub(1)) {
            let tex_y_local = (((y as f32 - (horizonte - sprite_size / 2.0)) / sprite_size)
                * frame_height as f32) as usize;
            let tex_y = y_offset + tex_y_local.min(frame_height.saturating_sub(1));

            if texture.get_alpha(tex_x, tex_y) == 0 {
                continue;
            }

            framebuffer.set_current_color(texture.get_pixel(tex_x, tex_y));
            framebuffer.point(x, y);
        }
    }
}
