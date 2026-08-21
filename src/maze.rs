use std::f32::consts::PI;
use std::fs::File;
use std::io::{BufRead, BufReader};

use nalgebra_glm::Vec2;

use crate::player::Player;

pub type Maze = Vec<Vec<char>>;

pub fn load_maze(filename: &str, block_size: usize) -> (Maze, Player, Vec<Vec2>) {
    let file = File::open(filename).expect("no se pudo abrir el archivo del laberinto");

    let reader = BufReader::new(file);

    let mut maze: Maze = Vec::new();

    let mut player_pos: Option<Vec2> = None;
    let mut pastillas: Vec<Vec2> = Vec::new();

    for (row, line) in reader.lines().enumerate() {
        let line = line.expect("no se pudo leer una línea del laberinto");

        let mut cells: Vec<char> = Vec::new();

        for (col, character) in line.chars().enumerate() {
            if character == 'p' {
                let x = col * block_size + block_size / 2;
                let y = row * block_size + block_size / 2;
                player_pos = Some(Vec2::new(x as f32, y as f32));

                cells.push(' ');
            } else if character == 'O' {
                let x = col * block_size + block_size / 2;
                let y = row * block_size + block_size / 2;
                pastillas.push(Vec2::new(x as f32, y as f32));

                cells.push(' ');
            } else {
                cells.push(character);
            }
        }

        maze.push(cells);
    }

    let player = Player {
        pos: player_pos.unwrap_or_else(|| Vec2::new(0.0, 0.0)),
        // ángulo de vista inicial; el jugador podrá girarlo con el teclado.
        a: PI / 3.0,
        use_mouse: false,
        y_was_down: false,
    };

    (maze, player, pastillas)
}

pub fn find_cell(maze: &Maze, block_size: usize, target: char) -> Option<Vec2> {
    for (row, line) in maze.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell.eq_ignore_ascii_case(&target) {
                let x = col * block_size + block_size / 2;
                let y = row * block_size + block_size / 2;
                return Some(Vec2::new(x as f32, y as f32));
            }
        }
    }
    None
}

/// Compara si dos posiciones en píxeles caen en la misma celda del grid.
pub fn same_cell(block_size: usize, a: Vec2, b: Vec2) -> bool {
    let ai = (a.x as usize / block_size, a.y as usize / block_size);
    let bi = (b.x as usize / block_size, b.y as usize / block_size);
    ai == bi
}

//Verifica si la posicion es pared, false si es camino libre
pub fn is_wall(maze: &Maze, block_size: usize, pos: Vec2) -> bool {
    let x = pos.x as usize / block_size;
    let y = pos.y as usize / block_size;

    if y >= maze.len() || x >= maze[y].len() {
        return true;
    }

    !matches!(maze[y][x], ' ' | 'g' | 'G')
}
