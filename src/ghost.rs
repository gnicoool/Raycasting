use std::collections::{HashMap, HashSet, VecDeque};

use nalgebra_glm::Vec2;
use rand::Rng;
use crate::maze::{Maze, is_wall};

type Cell = (i32, i32);

fn walkable(maze: &Maze, cell: Cell) -> bool {
    if cell.0 < 0 || cell.1 < 0 {
        return false;
    }
    match maze.get(cell.1 as usize).and_then(|row| row.get(cell.0 as usize)) {
        Some(&c) => matches!(c, ' ' | 'g' | 'G'),
        None => false,
    }
}

/// Recorre el mapa por celdas y devuelve la primera celda del camino más corto none si ya esta en la celda o no lo alcanza
fn next_cell_towards(maze: &Maze, block_size: usize, from: Vec2, to: Vec2) -> Option<Cell> {
    let block_size = block_size as i32;
    let start: Cell = (from.x as i32 / block_size, from.y as i32 / block_size);
    let goal: Cell = (to.x as i32 / block_size, to.y as i32 / block_size);

    if start == goal {
        return None;
    }

    let mut visited: HashSet<Cell> = HashSet::new();
    let mut came_from: HashMap<Cell, Cell> = HashMap::new();
    let mut queue: VecDeque<Cell> = VecDeque::new();

    visited.insert(start);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        if current == goal {
            break;
        }

        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (current.0 + dx, current.1 + dy);
            if walkable(maze, next) && visited.insert(next) {
                came_from.insert(next, current);
                queue.push_back(next);
            }
        }
    }

    if !visited.contains(&goal) {
        return None;
    }

    let mut step = goal;
    while let Some(&prev) = came_from.get(&step) {
        if prev == start {
            return Some(step);
        }
        step = prev;
    }

    None
}

pub const GHOST_SPRITE_PATHS: [&str; 4] = [
    "./assets/sprites/ghost_red.png",
    "./assets/sprites/ghost_pink.png",
    "./assets/sprites/ghost_orange.png",
    "./assets/sprites/ghost_cyan.png",
];

pub struct Ghost {
    pub pos: Vec2,
    pub speed: f32,
    pub sprite_index: usize,
}

impl Ghost {
    pub fn new(pos: Vec2) -> Self {
        let sprite_index = rand::thread_rng().gen_range(0..GHOST_SPRITE_PATHS.len());
        Ghost {
            pos,
            speed: 5.0,
            sprite_index,
        }
    }

    pub fn update(&mut self, player_pos: Vec2, maze: &Maze, block_size: usize) {
        let target = match next_cell_towards(maze, block_size, self.pos, player_pos) {
            Some((cx, cy)) => Vec2::new(
                cx as f32 * block_size as f32 + block_size as f32 / 2.0,
                cy as f32 * block_size as f32 + block_size as f32 / 2.0,
            ),
            None => player_pos,
        };

        let direction = target - self.pos;
        let distance = direction.magnitude();

        if distance > 1.0 {
            let normalized = direction / distance;
            let new_pos = Vec2::new(
                self.pos.x + normalized.x * self.speed,
                self.pos.y + normalized.y * self.speed,
            );

            if !is_wall(maze, block_size, new_pos) {
                self.pos = new_pos;
            }
        }
    }
}