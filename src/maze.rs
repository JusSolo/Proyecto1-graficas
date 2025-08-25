// maze.rs

use std::fs::File;
use std::io::{BufRead, BufReader};

pub type Maze = Vec<Vec<char>>;

pub fn load_maze(filename: &str) -> Maze {
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect()
}

pub fn find_player_start(maze: &Maze, block_size: usize) -> Option<(f32, f32)> {
    for (y, row) in maze.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == 'g' {
                // Calcular la posición central del bloque
                let center_x = (x * block_size) + (block_size / 2);
                let center_y = (y * block_size) + (block_size / 2);
                return Some((center_x as f32, center_y as f32));
            }
        }
    }
    None
}

pub fn find_enemies(maze: &Maze, block_size: usize) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for (y, row) in maze.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == 'e' {
                let cx = (x * block_size) + (block_size / 2);
                let cy = (y * block_size) + (block_size / 2);
                out.push((cx as f32, cy as f32));
            }
        }
    }
    out
}
