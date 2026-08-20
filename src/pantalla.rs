use crate::framebuffer::Framebuffer;
use crate::texture::Texture;

const LETTER_WIDTH: usize = 5;
const LETTER_HEIGHT: usize = 7;

fn letter_symbol(c: char) -> Option<[u8; LETTER_HEIGHT]> {
    match c {
        'A' => Some([0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'B' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110]),
        'C' => Some([0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111]),
        'D' => Some([0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110]),
        'E' => Some([0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111]),
        'G' => Some([0b01111, 0b10000, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111]),
        'I' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111]),
        'J' => Some([0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100]),
        'L' => Some([0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111]),
        'M' => Some([0b10001, 0b11011, 0b10101, 0b10001, 0b10001, 0b10001, 0b10001]),
        'N' => Some([0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001]),
        'O' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'P' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000]),
        'R' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001]),
        'S' => Some([0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110]),
        'T' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        'U' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'V' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100]),
        _ => None,
    }
}

fn draw_menu_letter(framebuffer: &mut Framebuffer, xo: usize, yo: usize, scale: usize, c: char) {
    let Some(glyph) = letter_symbol(c) else { return };

    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..LETTER_WIDTH {
            if (bits >> (LETTER_WIDTH - 1 - col)) & 1 == 0 {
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

fn menu_text_width(text: &str, scale: usize) -> usize {
    let advance = (LETTER_WIDTH + 1) * scale;
    text.chars().count() * advance
}

fn draw_menu_text(framebuffer: &mut Framebuffer, xo: usize, yo: usize, scale: usize, text: &str, color: u32) {
    framebuffer.set_current_color(color);
    let advance = (LETTER_WIDTH + 1) * scale;
    for (i, c) in text.chars().enumerate() {
        draw_menu_letter(framebuffer, xo + i * advance, yo, scale, c);
    }
}

fn draw_menu_text_centered(framebuffer: &mut Framebuffer, container_width: usize, yo: usize, scale: usize, text: &str, color: u32) {
    let width = menu_text_width(text, scale);
    let xo = container_width.saturating_sub(width) / 2;
    draw_menu_text(framebuffer, xo, yo, scale, text, color);
}

fn fill_background(framebuffer: &mut Framebuffer, color: u32) {
    framebuffer.set_current_color(color);
    for y in 0..framebuffer.height {
        for x in 0..framebuffer.width {
            framebuffer.point(x, y);
        }
    }
}

/// Dibuja un sprite con transparencia
fn draw_sprite(framebuffer: &mut Framebuffer, sprite: &Texture, xo: usize, yo: usize, scale: usize) {
    for sy in 0..sprite.height {
        for sx in 0..sprite.width {
            if sprite.get_alpha(sx, sy) < 128 {
                continue;
            }
            framebuffer.set_current_color(sprite.get_pixel(sx, sy));
            let px = xo + sx * scale;
            let py = yo + sy * scale;
            for dx in 0..scale {
                for dy in 0..scale {
                    framebuffer.point(px + dx, py + dy);
                }
            }
        }
    }
}

/// Para dibujar varias sprites en fila
fn draw_sprite_row(framebuffer: &mut Framebuffer, sprites: &[Texture], yo: usize, scale: usize, gap: usize) {
    let sprite_w = sprites.first().map(|s| s.width).unwrap_or(0) * scale;
    let spacing = sprite_w + gap;
    let total_w = spacing * sprites.len().saturating_sub(1) + sprite_w;
    let start_x = framebuffer.width.saturating_sub(total_w) / 2;

    for (i, sprite) in sprites.iter().enumerate() {
        draw_sprite(framebuffer, sprite, start_x + i * spacing, yo, scale);
    }
}

/// Pantalla de bienvenida
pub fn render_welcome_screen(framebuffer: &mut Framebuffer, sprites: &[Texture]) {
    fill_background(framebuffer, 0x0a0a2a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 90, 8, "BIENVENIDO", 0xFFFF00);

    let sprite_scale = 5;
    let sprite_y = framebuffer.height / 2 - (32 * sprite_scale) / 2;
    draw_sprite_row(framebuffer, sprites, sprite_y, sprite_scale, 30);

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 4, "ENTER JUGAR", 0x00FF00);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}

/// Pantalla de exito
pub fn render_success_screen(framebuffer: &mut Framebuffer, sprites: &[Texture]) {
    fill_background(framebuffer, 0x0a2a0a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 90, 8, "GANASTE", 0xFFFF00);

    let sprite_scale = 5;
    let sprite_y = framebuffer.height / 2 - (32 * sprite_scale) / 2;
    draw_sprite_row(framebuffer, sprites, sprite_y, sprite_scale, 30);

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 4, "R JUGAR DE NUEVO", 0x00FF00);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}

/// Pantalla game over
pub fn render_gameover_screen(framebuffer: &mut Framebuffer, sprites: &[Texture]) {
    fill_background(framebuffer, 0x2a0a0a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 90, 8, "GAME OVER", 0xFF3333);

    let sprite_scale = 6;
    let sprite_y = framebuffer.height / 2 - (32 * sprite_scale) / 2;
    draw_sprite_row(framebuffer, sprites, sprite_y, sprite_scale, 40);

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 4, "R JUGAR DE NUEVO", 0xFFFFFF);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}
