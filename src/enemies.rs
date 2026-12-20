use macroquad::prelude::*;
use crate::rooms::{EnemyType, EnemyWave, SpawnPoint};

#[derive(Clone)]
pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub health: i32,
    pub speed: f32,
    pub attack_cooldown: f32,
    pub max_health: i32,
    pub knockback_velocity: Vec2,
    pub knockback_timer: f32,
    pub knockback_resistance: f32,
}


pub fn get_enemy_stats(enemy_type: &EnemyType) -> (i32, f32, f32) {
    match enemy_type {
        EnemyType::Goblin => (30, 100.0, 1.0),
        EnemyType::Orc => (60, 70.0, 1.5),
        EnemyType::Skeleton => (40, 90.0, 1.0),
        EnemyType::Kobold => (20, 120.0, 0.8),
        EnemyType::Zombie => (70, 50.0, 2.0),
        EnemyType::Wolf => (35, 150.0, 0.8),
        EnemyType::Gremlin => (25, 130.0, 0.8),
    }
}

pub fn spawn_enemies(
    enemies: &mut Vec<Enemy>,
    spawn_points: &[SpawnPoint],
    room_x: usize,
    room_y: usize,
    tile_size: f32,
) {
    for spawn_point in spawn_points {
        let x = (room_x + spawn_point.x) as f32 * tile_size;
        let y = (room_y + spawn_point.y) as f32 * tile_size;

        enemies.push(Enemy {
            x,
            y,
            spawn_x: x,
            spawn_y: y,
            health: 30,
            max_health: 30,
            speed: 100.0,
            attack_cooldown: 0.0,
            knockback_velocity: vec2(0.0, 0.0),
            knockback_timer: 0.0,
            knockback_resistance: 1.0,
        });
    }
}



pub fn spawn_wave(
    enemies: &mut Vec<Enemy>,
    wave: &EnemyWave,
    dungeon: &[Vec<i32>],
    room_spawn_points: &[SpawnPoint],
    room_x: usize,
    room_y: usize,
    tile_size: f32,
) {
    for spawn in &wave.spawns {
        let (health, speed, knockback_resistance) = get_enemy_stats(&spawn.enemy_type);

        if spawn.spawn_points.is_empty() {
            continue;
        }

        for i in 0..spawn.amount {
            let point_index = spawn.spawn_points[i % spawn.spawn_points.len()];

            if let Some(point) = room_spawn_points.get(point_index) {
                let x = (room_x + point.x) as f32 * tile_size;
                let y = (room_y + point.y) as f32 * tile_size;
                let tile_x = room_x + point.x;
                let tile_y = room_y + point.y;

                if dungeon[tile_y][tile_x] != 1 {
                    continue;
                }

                enemies.push(Enemy {
                    x,
                    y,
                    spawn_x: x,
                    spawn_y: y,
                    health,
                    max_health: health,
                    speed,
                    attack_cooldown: 0.0,
                    knockback_velocity: vec2(0.0, 0.0),
                    knockback_timer: 0.0,
                    knockback_resistance,
                });
            }
        }
    }
}