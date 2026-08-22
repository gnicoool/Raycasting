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
        'H' => Some([0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'I' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111]),
        'J' => Some([0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100]),
        'L' => Some([0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111]),
        'M' => Some([0b10001, 0b11011, 0b10101, 0b10001, 0b10001, 0b10001, 0b10001]),
        'N' => Some([0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001]),
        'O' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'P' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000]),
        'Q' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101]),
        'R' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001]),
        'S' => Some([0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110]),
        'T' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        'U' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'V' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100]),
        'W' => Some([0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010]),
        'Y' => Some([0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100]),
        '1' => Some([0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        '2' => Some([0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111]),
        'Z' => Some([0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111]),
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

/// Dibuja un cuadro de una spritesheet como render_sprite_grid_frame
fn draw_sprite_grid_frame(
    framebuffer: &mut Framebuffer,
    sprite: &Texture,
    xo: usize,
    yo: usize,
    scale: usize,
    frame_index: usize,
    cols: usize,
    rows: usize,
    flip_x: bool,
) {
    let cols = cols.max(1);
    let rows = rows.max(1);
    let frame_w = sprite.width / cols;
    let frame_h = sprite.height / rows;
    let frame_index = frame_index.min(cols * rows - 1);
    let x_off = (frame_index % cols) * frame_w;
    let y_off = (frame_index / cols) * frame_h;

    for sy in 0..frame_h {
        for sx in 0..frame_w {
            let sample_x = if flip_x { frame_w - 1 - sx } else { sx };
            let tex_x = x_off + sample_x;
            let tex_y = y_off + sy;
            if sprite.get_alpha(tex_x, tex_y) < 128 {
                continue;
            }
            framebuffer.set_current_color(sprite.get_pixel(tex_x, tex_y));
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

fn draw_sprite(framebuffer: &mut Framebuffer, sprite: &Texture, xo: usize, yo: usize, scale: usize, flip_x: bool) {
    draw_sprite_grid_frame(framebuffer, sprite, xo, yo, scale, 0, 1, 1, flip_x);
}

fn draw_sprite_row(framebuffer: &mut Framebuffer, sprites: &[Texture], yo: usize, scale: usize, gap: usize) {
    let sprite_w = sprites.first().map(|s| s.width).unwrap_or(0) * scale;
    let spacing = sprite_w + gap;
    let total_w = spacing * sprites.len().saturating_sub(1) + sprite_w;
    let start_x = framebuffer.width.saturating_sub(total_w) / 2;

    for (i, sprite) in sprites.iter().enumerate() {
        draw_sprite(framebuffer, sprite, start_x + i * spacing, yo, scale, false);
    }
}

/// Fila de sprites
fn draw_sprite_frame_row(
    framebuffer: &mut Framebuffer,
    items: &[(&Texture, usize, usize, usize)],
    yo: usize,
    scale: usize,
    gap: usize,
) {
    let widths: Vec<usize> = items
        .iter()
        .map(|&(tex, cols, _, _)| (tex.width / cols.max(1)) * scale)
        .collect();
    let total_w: usize = widths.iter().sum::<usize>() + gap * items.len().saturating_sub(1);
    let mut x = framebuffer.width.saturating_sub(total_w) / 2;

    for (i, &(tex, cols, rows, frame)) in items.iter().enumerate() {
        draw_sprite_grid_frame(framebuffer, tex, x, yo, scale, frame, cols, rows, false);
        x += widths[i] + gap;
    }
}


/// Hace rebotar un valor entre 0 y `range` (movimiento de ida y vuelta tipo "ping-pong").
fn ping_pong(t: f32, range: f32) -> f32 {
    if range <= 0.0 {
        return 0.0;
    }
    let cycle = 2.0 * range;
    let x = t.rem_euclid(cycle);
    if x < range {
        x
    } else {
        cycle - x
    }
}

fn chomp_frame(elapsed_secs: f32, speed: f32) -> usize {
    ping_pong(elapsed_secs * speed, 2.0).round() as usize
}

fn dead_ghost_blink_frame(elapsed_secs: f32) -> usize {
    const BLINK_INTERVAL_SECS: f32 = 0.35;
    ((elapsed_secs / BLINK_INTERVAL_SECS) as usize) % 2
}

pub const WELCOME_OPTION_COUNT: usize = 3;
const WELCOME_OPTION_LABELS: [&str; WELCOME_OPTION_COUNT] = ["NIVEL 1", "NIVEL 2", "CONTROLES"];

/// Pantalla de bienvenida
pub fn render_welcome_screen(
    framebuffer: &mut Framebuffer,
    ghosts: &[Texture],
    pacman: &Texture,
    dead_ghost: &Texture,
    elapsed_secs: f32,
    selected_option: usize,
) {
    fill_background(framebuffer, 0x0a0a2a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 60, 7, "BIENVENIDO", 0xFFFF00);

    let scale = 3;
    let sprite_y = 170;

    let mut items: Vec<(&Texture, usize, usize, usize)> =
        ghosts.iter().map(|g| (g, 1, 1, 0)).collect();
    const WELCOME_CHOMP_SPEED: f32 = 9.0; // cuadros por segundo
    items.push((pacman, 2, 2, chomp_frame(elapsed_secs, WELCOME_CHOMP_SPEED)));
    items.push((dead_ghost, 1, 2, dead_ghost_blink_frame(elapsed_secs)));

    draw_sprite_frame_row(framebuffer, &items, sprite_y, scale, 20);

    let menu_start_y = 400;
    let menu_gap = 70;
    for (i, label) in WELCOME_OPTION_LABELS.iter().enumerate() {
        let color = if i == selected_option { 0xFFFF00 } else { 0xAAAAAA };
        let text_scale = if i == selected_option { 6 } else { 5 };
        draw_menu_text_centered(framebuffer, framebuffer.width, menu_start_y + i * menu_gap, text_scale, label, color);
    }

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 140, 3, "ARRIBA ABAJO ELEGIR", 0xCCCCCC);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 3, "ENTER SELECCIONAR", 0x00FF00);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}

/// Pantalla de controles
pub fn render_controls_screen(framebuffer: &mut Framebuffer) {
    fill_background(framebuffer, 0x0a0a2a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 45, 7, "CONTROLES", 0xFFFF00);

    let move_lines = [
        "W PARA MOVERSE ADELANTE",
        "S PARA MOVERSE ATRAS",
        "A PARA ROTAR IZQUIERDA",
        "D PARA ROTAR DERECHA",
        "Y PARA ROTAR CON MOUSE",
    ];
    for (i, line) in move_lines.iter().enumerate() {
        draw_menu_text_centered(framebuffer, framebuffer.width, 150 + i * 45, 4, line, 0xFFFFFF);
    }

    let rule_lines = [
        "EVITA AL ENEMIGO",
        "COME PASTILLAS PARA MATAR AL ENEMIGO",
        "MATA 2 VECES AL ENEMIGO PARA DESBLOQUEAR LA SALIDA",
        "LA SALIDA ES LA CEREZA (PUNTO VERDE)",
    ];
    for (i, line) in rule_lines.iter().enumerate() {
        draw_menu_text_centered(framebuffer, framebuffer.width, 430 + i * 45, 4, line, 0x00FFFF);
    }

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC VOLVER", 0xFF5555);
}

/// Pantalla de exito
pub fn render_success_screen(framebuffer: &mut Framebuffer, miss_pacman: &Texture, pacman: &Texture, elapsed_secs: f32) {
    fill_background(framebuffer, 0x0a0a2a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 90, 8, "GANASTE", 0xFFFF00);

    let scale = 6;
    let frame_w = (miss_pacman.width / 2) * scale;
    let frame_h = (miss_pacman.height / 2) * scale;
    let sprite_y = framebuffer.height / 2 - frame_h / 2;

    const SLIDE_DURATION: f32 = 1.4;
    let t = (elapsed_secs / SLIDE_DURATION).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t) * (1.0 - t);

    const KISS_GAP: usize = 12;
    let center = framebuffer.width / 2;
    let final_left_x = center.saturating_sub(KISS_GAP / 2 + frame_w) as f32;
    let final_right_x = (center + KISS_GAP / 2) as f32;

    let start_left_x = 0.0;
    let start_right_x = (framebuffer.width - frame_w) as f32;

    let miss_pacman_x = (start_left_x + (final_left_x - start_left_x) * eased) as usize;
    let pacman_x = (start_right_x + (final_right_x - start_right_x) * eased) as usize;

    const KISS_CHOMP_SPEED: f32 = 3.0; // cuadros por segundo, despacio
    let frame = chomp_frame(elapsed_secs, KISS_CHOMP_SPEED);

    draw_sprite_grid_frame(framebuffer, miss_pacman, miss_pacman_x, sprite_y, scale, frame, 2, 2, false);
    draw_sprite_grid_frame(framebuffer, pacman, pacman_x, sprite_y, scale, frame, 2, 2, true);

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 4, "R MENU", 0x00FF00);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}

/// Pantalla game over
pub fn render_gameover_screen(framebuffer: &mut Framebuffer, sprites: &[Texture]) {
    fill_background(framebuffer, 0x0a0a2a);

    draw_menu_text_centered(framebuffer, framebuffer.width, 90, 8, "GAME OVER", 0xFF3333);

    let sprite_scale = 6;
    let sprite_y = framebuffer.height / 2 - (32 * sprite_scale) / 2;
    draw_sprite_row(framebuffer, sprites, sprite_y, sprite_scale, 40);

    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 100, 4, "R MENU", 0xFFFFFF);
    draw_menu_text_centered(framebuffer, framebuffer.width, framebuffer.height - 60, 4, "ESC SALIR", 0xFF5555);
}
