// caster.rs
use raylib::color::Color;

use crate::framebuffer::Framebuffer;
use crate::maze::Maze;
use crate::player::Player;

pub struct Intersect {
    pub distance: f32,
    pub impact: char,
    pub tx: usize, // 0..31 para texturas 32x32
}

pub fn cast_ray(
    framebuffer: &mut Framebuffer,
    maze: &Maze,
    player: &Player,
    a: f32,
    block_size: usize,
    draw_line: bool,
) -> Intersect {
    let mut d = 0.0f32;
    framebuffer.set_current_color(Color::WHITESMOKE);

    let map_h = maze.len();
    let map_w = maze.first().map(|r| r.len()).unwrap_or(0);
    let max_dist =
        (((map_w.max(1) * block_size).pow(2) + (map_h.max(1) * block_size).pow(2)) as f32).sqrt();

    loop {
        let fx = player.pos.x + d * a.cos();
        let fy = player.pos.y + d * a.sin();

        if fx < 0.0 || fy < 0.0 {
            return Intersect {
                distance: max_dist,
                impact: ' ',
                tx: 0,
            };
        }

        let x = fx as usize;
        let y = fy as usize;

        let i = x / block_size;
        let j = y / block_size;

        if j >= map_h || i >= map_w {
            return Intersect {
                distance: max_dist,
                impact: ' ',
                tx: 0,
            };
        }

        let cell = maze[j][i];

        // g y e son suelo (NO pared)
        let is_floor_marker = cell == 'g' || cell == 'e' || cell == ' ';
        if !is_floor_marker {
            // Coordenadas dentro del bloque
            let hitx = x - i * block_size; // 0..block_size-1
            let hity = y - j * block_size; // 0..block_size-1

            // ¿golpe vertical u horizontal? Si estamos muy cerca del borde izq/der, asumimos vertical
            let near_vertical = hitx < 1 || hitx >= block_size.saturating_sub(1);
            let base = if near_vertical { hity } else { hitx };

            // Mapear a 0..31 para textura 32×32
            let mut tx = ((base as f32 / block_size as f32) * 31.0).round() as isize;
            if tx < 0 {
                tx = 0;
            }
            if tx > 31 {
                tx = 31;
            }

            // distancia perpendicular para evitar fisheye
            let perp_d = (d * (player.a - a).cos().abs()).max(0.0001);

            return Intersect {
                distance: perp_d,
                impact: cell, // puede ser '#','M','K','X', etc.
                tx: tx as usize,
            };
        }

        if draw_line {
            if x < framebuffer.width as usize && y < framebuffer.height as usize {
                framebuffer.set_pixel(x as u32, y as u32);
            }
        }

        d += 1.0;
        if d > max_dist {
            return Intersect {
                distance: max_dist,
                impact: ' ',
                tx: 0,
            };
        }
    }
}
