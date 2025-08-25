// main.rs
#![allow(unused_imports)]
#![allow(dead_code)]

mod caster;
mod enemy;
mod framebuffer;
mod line;
mod maze;
mod player;
mod textures;

use caster::{Intersect, cast_ray};
use enemy::Enemy;
use framebuffer::Framebuffer;
use line::line;
use maze::find_enemies;
use maze::{Maze, load_maze};
use player::{Player, process_events};
use textures::TextureManager;

use raylib::prelude::*;
use std::f32::consts::PI;
use std::thread;
use std::time::Duration;

const TRANSPARENT_COLOR: Color = Color::new(152, 0, 136, 255);

fn draw_sprite(
    framebuffer: &mut Framebuffer,
    player: &Player,
    enemy: &Enemy,
    texture_manager: &TextureManager,
) {
    // Ángulo al enemigo
    let sprite_a = (enemy.pos.y - player.pos.y).atan2(enemy.pos.x - player.pos.x);
    let mut angle_diff = sprite_a - player.a;

    // Normaliza ángulo a [-PI, PI]
    while angle_diff > std::f32::consts::PI {
        angle_diff -= 2.0 * std::f32::consts::PI;
    }
    while angle_diff < -std::f32::consts::PI {
        angle_diff += 2.0 * std::f32::consts::PI;
    }

    // Fuera del FOV
    if angle_diff.abs() > player.fov / 2.0 {
        return;
    }

    // Distancia
    let sprite_d =
        ((player.pos.x - enemy.pos.x).powi(2) + (player.pos.y - enemy.pos.y).powi(2)).sqrt();

    if sprite_d < 50.0 || sprite_d > 1000.0 {
        return;
    }

    let screen_h = framebuffer.height as f32;
    let screen_w = framebuffer.width as f32;

    // Tamaño proyectado (usando 32x32 como tienes)
    let sprite_size = (screen_h / sprite_d) * 70.0;
    let screen_x = ((angle_diff / player.fov) + 0.5) * screen_w;

    // Top-left
    let start_x = (screen_x - sprite_size / 2.0).max(0.0) as usize;
    let start_y = (screen_h / 2.0 - sprite_size / 2.0).max(0.0) as usize;
    let sprite_size_usize = sprite_size as usize;

    let end_x = (start_x + sprite_size_usize).min(framebuffer.width as usize);
    let end_y = (start_y + sprite_size_usize).min(framebuffer.height as usize);

    for x in start_x..end_x {
        for y in start_y..end_y {
            // ✅ usar texturas de 32x32 (TUS TEXTURAS)
            let tx = ((x - start_x) * 32 / sprite_size_usize) as u32;
            let ty = ((y - start_y) * 32 / sprite_size_usize) as u32;

            let color = texture_manager.get_pixel_color(enemy.texture_key, tx, ty);

            if color != TRANSPARENT_COLOR {
                framebuffer.set_current_color(color);
                framebuffer.set_pixel(x as u32, y as u32);
            }
        }
    }
}

fn draw_cell(framebuffer: &mut Framebuffer, xo: usize, yo: usize, block_size: usize, cell: char) {
    if cell == ' ' {
        return;
    }

    // Usar color basado en el tipo de celda
    let color = match cell {
        'M' => Color::RED,
        'K' => Color::BLUE,
        'X' => Color::GREEN,
        _ => Color::WHITE,
    };

    framebuffer.set_current_color(color);

    for x in xo..xo + block_size {
        for y in yo..yo + block_size {
            framebuffer.set_pixel(x as u32, y as u32);
        }
    }
}

pub fn render_maze(framebuffer: &mut Framebuffer, maze: &Maze, block_size: usize, player: &Player) {
    for (row_index, row) in maze.iter().enumerate() {
        for (col_index, &cell) in row.iter().enumerate() {
            let xo = col_index * block_size;
            let yo = row_index * block_size;
            draw_cell(framebuffer, xo, yo, block_size, cell);
        }
    }

    framebuffer.set_current_color(Color::YELLOW);

    let num_rays = 5;
    for i in 0..num_rays {
        let current_ray = i as f32 / num_rays as f32;
        let a = player.a - (player.fov / 2.0) + (player.fov * current_ray);
        cast_ray(framebuffer, &maze, &player, a, block_size, true);
    }
}

fn render_world(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    block_size: usize,
    player: &Player,
    texture_cache: &TextureManager,
) {
    let num_rays = framebuffer.width;
    let hh = framebuffer.height as f32 / 2.0;

    for i in 0..num_rays {
        let current_ray = i as f32 / num_rays as f32;
        let a = player.a - (player.fov / 2.0) + (player.fov * current_ray);
        let intersect = cast_ray(framebuffer, maze, player, a, block_size, false);

        // si no chocamos con nada, dibuja solo techo/piso (sin banda blanca)
        if intersect.impact == ' ' {
            for y in 0..framebuffer.height as usize {
                if y < hh as usize {
                    let tx = (i as f32 * 0.5) as u32 % 32;
                    let ty = (y as f32 * 0.5) as u32 % 32;
                    let color = texture_cache.get_pixel_color('C', tx, ty);
                    framebuffer.set_current_color(color);
                    framebuffer.set_pixel(i, y as u32);
                } else {
                    let tx = (i as f32 * 0.5) as u32 % 32;
                    let ty = (y as f32 * 0.5) as u32 % 32;
                    let color = texture_cache.get_pixel_color('F', tx, ty);
                    framebuffer.set_current_color(color);
                    framebuffer.set_pixel(i, y as u32);
                }
            }
            continue;
        }

        let distance_to_wall = intersect.distance;
        let distance_to_projection_plane = 70.0;
        let stake_height = (hh / distance_to_wall) * distance_to_projection_plane;

        let stake_top = (hh - (stake_height / 2.0)).max(0.0) as usize;
        let stake_bottom =
            (hh + (stake_height / 2.0)).min((framebuffer.height - 1) as f32) as usize;

        for y in 0..framebuffer.height as usize {
            if y < stake_top {
                let tx = (i as f32 * 0.5) as u32 % 32;
                let ty = (y as f32 * 0.5) as u32 % 32;
                let color = texture_cache.get_pixel_color('C', tx, ty);
                framebuffer.set_current_color(color);
                framebuffer.set_pixel(i, y as u32);
            } else if y > stake_bottom {
                let tx = (i as f32 * 0.5) as u32 % 32;
                let ty = (y as f32 * 0.5) as u32 % 32;
                let color = texture_cache.get_pixel_color('F', tx, ty);
                framebuffer.set_current_color(color);
                framebuffer.set_pixel(i, y as u32);
            } else {
                // Textura de pared: mapea '#' a una existente (p.ej. 'M')
                let wall_ch = match intersect.impact {
                    '#' => 'M',
                    'M' | 'K' | 'X' => intersect.impact,
                    _ => 'M', // fallback seguro
                };

                let ty = ((y as f32 - stake_top as f32) / (stake_bottom as f32 - stake_top as f32))
                    * 31.0;
                let ty = ty.clamp(0.0, 31.0) as u32;

                let color = texture_cache.get_pixel_color(wall_ch, intersect.tx as u32, ty);
                framebuffer.set_current_color(color);
                framebuffer.set_pixel(i, y as u32);
            }
        }
    }
}

fn render_enemies(
    framebuffer: &mut Framebuffer,
    player: &Player,
    texture_cache: &TextureManager,
    enemies: &[Enemy],
) {
    for enemy in enemies {
        draw_sprite(framebuffer, player, enemy, texture_cache);
    }
}

fn main() {
    let window_width = 1300;
    let window_height = 900;
    let block_size = 32; // <= alinea con texturas 32x32

    let (mut window, raylib_thread) = raylib::init()
        .size(window_width, window_height)
        .title("Raycaster Example")
        .log_level(TraceLogLevel::LOG_WARNING)
        .build();

    let mut framebuffer = Framebuffer::new(window_width as u32, window_height as u32);
    framebuffer.set_background_color(Color::new(50, 50, 100, 255));

    let maze = load_maze("maze.txt");

    let player_start = maze::find_player_start(&maze, block_size).unwrap_or((150.0, 150.0));
    let mut player = Player {
        pos: Vector2::new(player_start.0, player_start.1),
        a: std::f32::consts::PI / 3.0,
        fov: std::f32::consts::PI / 3.0,
    };

    let texture_cache = TextureManager::new(&mut window, &raylib_thread);

    // --- ENEMIGOS DESDE EL MAPA ---
    let enemies_from_map: Vec<Enemy> = find_enemies(&maze, block_size)
        .into_iter()
        .map(|(x, y)| Enemy::new(x, y, 'e'))
        .collect();

    let mut mode = "3D";

    while !window.window_should_close() {
        framebuffer.clear();
        process_events(&mut player, &window);

        if window.is_key_pressed(KeyboardKey::KEY_M) {
            mode = if mode == "2D" { "3D" } else { "2D" };
            println!("Modo cambiado a: {}", mode);
        }

        if mode == "2D" {
            render_maze(&mut framebuffer, &maze, block_size, &player);
        } else {
            render_world(&mut framebuffer, &maze, block_size, &player, &texture_cache);
            // pasa los enemigos encontrados
            render_enemies(&mut framebuffer, &player, &texture_cache, &enemies_from_map);
        }

        framebuffer.swap_buffers(&mut window, &raylib_thread);
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
