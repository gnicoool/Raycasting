use std::f32::consts::PI;
use std::time::Duration;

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
pub fn render_minimap(framebuffer: &mut Framebuffer, maze: &Maze, player: &Player) {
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
) {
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
}

/// Dibuja una imagen escalada a todo el framebuffer.
pub fn render_end_screen(framebuffer: &mut Framebuffer, image: &Texture) {
    for y in 0..framebuffer.height {
        let tex_y = y * image.height / framebuffer.height;
        for x in 0..framebuffer.width {
            let tex_x = x * image.width / framebuffer.width;
            framebuffer.set_current_color(image.get_pixel(tex_x, tex_y));
            framebuffer.point(x, y);
        }
    }
}