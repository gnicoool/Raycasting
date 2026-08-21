use crate::framebuffer::Framebuffer;
use crate::maze::Maze;
use crate::player::Player;

/// Distancia de un rayo y con que choco
pub struct Intersect {
    pub distance: f32,
    pub impact: char,
    pub side: u8,
    /// Posición fraccional (0.0-1.0) del impacto a lo largo de la cara de la
    /// pared, usada para elegir la columna de la textura.
    pub hit_offset: f32,
}

pub fn cast_ray(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    player: &Player,
    a: f32,
    block_size: usize,
    draw: bool,
) -> Intersect {
    let block_size = block_size as f32;

    // posicion del jugador en unidades de celda
    let pos_x = player.pos.x / block_size;
    let pos_y = player.pos.y / block_size;

    // vector direccion del rayo
    let ray_dir_x = a.cos();
    let ray_dir_y = a.sin();

    let mut map_x = pos_x as i32;
    let mut map_y = pos_y as i32;

    let delta_dist_x = if ray_dir_x == 0.0 { 1e30 } else { (1.0 / ray_dir_x).abs() };
    let delta_dist_y = if ray_dir_y == 0.0 { 1e30 } else { (1.0 / ray_dir_y).abs() };

    // hacia donde se mueve el rayo en la cuadricula, y caunto falta para la primera linea
    let step_x: i32;
    let step_y: i32;
    let mut side_dist_x: f32;
    let mut side_dist_y: f32;

    if ray_dir_x < 0.0 {
        step_x = -1;
        side_dist_x = (pos_x - map_x as f32) * delta_dist_x;
    } else {
        step_x = 1;
        side_dist_x = (map_x as f32 + 1.0 - pos_x) * delta_dist_x;
    }

    if ray_dir_y < 0.0 {
        step_y = -1;
        side_dist_y = (pos_y - map_y as f32) * delta_dist_y;
    } else {
        step_y = 1;
        side_dist_y = (map_y as f32 + 1.0 - pos_y) * delta_dist_y;
    }

    // side: 0 = si va en vertical (este/oeste), 1 = si va en horizontal (norte/sur)
    let mut side;

    loop {
        if side_dist_x < side_dist_y {
            side_dist_x += delta_dist_x;
            map_x += step_x;
            side = 0;
        } else {
            side_dist_y += delta_dist_y;
            map_y += step_y;
            side = 1;
        }

        let out_of_bounds = map_y < 0
            || map_x < 0
            || map_y as usize >= maze.len()
            || map_x as usize >= maze[map_y as usize].len();

        let cell = if out_of_bounds {
            '#'
        } else {
            maze[map_y as usize][map_x as usize]
        };

        if !matches!(cell, ' ' | 'g' | 'G') {
            // distancia cruda por celda que recorre hasta que choca, se resta delta porque ya se sumó de más al entrar a la celda con la pared
            let dist_cells = if side == 0 {
                side_dist_x - delta_dist_x
            } else {
                side_dist_y - delta_dist_y
            };
            let distance = dist_cells * block_size;

            // Punto exacto (en unidades de celda) donde el rayo cruzó la cara
            // de la pared; su parte fraccional indica qué columna de la
            // textura corresponde a este rayo.
            let wall_hit = if side == 0 {
                pos_y + dist_cells * ray_dir_y
            } else {
                pos_x + dist_cells * ray_dir_x
            };
            let hit_offset = wall_hit - wall_hit.floor();

            if draw {
                framebuffer.set_current_color(0xFFDDDD);
                let steps = distance as i32;
                for s in 0..steps {
                    let x = (player.pos.x + s as f32 * ray_dir_x) as usize;
                    let y = (player.pos.y + s as f32 * ray_dir_y) as usize;
                    framebuffer.point(x, y);
                }
            }

            return Intersect { distance, impact: cell, side, hit_offset };
        }
    }
}