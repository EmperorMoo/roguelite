use macroquad::math::EulerRot::XZY;
use macroquad::prelude::*;
use std::env;
use std::path::PathBuf;
use std::thread::current;

// This is a helper function that fixes the path for relative paths
fn resolve_path(relative_path: &str) -> PathBuf {
    if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let candidate = exe_dir.join(relative_path);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    PathBuf::from(relative_path)
}
#[macroquad::main("Number 15: Burger King Foot lettuce.")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut player_health = 100;
    let mut damage_cooldown = 0.0;
    let mut game_over = false;
    let mut player_x: f32 = 400.0;
    let mut player_y: f32 = 300.0;
    let mut camera = Camera2D {
        target: vec2(player_x + 32.0, player_y + 32.0),
        zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
        ..Default::default()
    };
    let player_speed: f32 = 600.0;
    let mut player_facing_left = false;
    let player_texture = load_texture(resolve_path("assets/characters/warrior/Warrior V2.png").to_str().unwrap()).await.unwrap();
    player_texture.set_filter(FilterMode::Nearest);
    let tile_size: f32 = 64.0;
    let dungeon_width: usize = 100;
    let dungeon_height: usize = 100;
    let mut dungeon = vec![vec![0; dungeon_width]; dungeon_height];
    let mut was_on_pit = false;
    let mut can_take_pit_damage = true;
    let mut enemies:Vec<Enemy> = Vec::new();
    let mut current_wave = 0;
    let mut wave_started = false;
    let mut encounter_complete = false;
    let player_damage = 20;
    let player_attack_range = 150.0;
    let mut player_attack_cooldown = 0.0;
    let mut knockback_velocity = vec2(0.0, 0.0);
    let knockback_strength = 700.0;
    let mut knockback_timer = 0.0;
    let mut invincibility_timer = 0.0;
    let mut selected_destination: Option<RoomType> = None;
    let mut room_transition = false;



    let combat_rooms: Vec<RoomTemplate> = Vec::from([
        RoomTemplate {
            width: 40,
            height: 30,
            shape: RoomShape::Rectangle,
            doors: vec![
                Door {
                    direction: DoorDirection::North, 
                    room_type: RoomType::Treasure,
                },
                Door {
                    direction: DoorDirection::South, 
                    room_type: RoomType::Rest,
                },
                Door {
                    direction: DoorDirection::East,
                    room_type: RoomType::Combat,
                },
                Door {
                    direction: DoorDirection::West,
                    room_type: RoomType::Combat,
                },   
            ],
            
            obstacles: vec![
                // Corner pillars
                Obstacle { 
                    x: 6, 
                    y: 5, 
                    width: 3, 
                    height: 3,
                    obstacle_type:
                ObstacleType::Pillar,
                },
                Obstacle { 
                    x: 31, 
                    y: 5, 
                    width: 3, 
                    height: 3,
                    obstacle_type:
                ObstacleType::Pillar
                },

                // Lower pillars
                Obstacle { 
                    x: 6, 
                    y: 22, 
                    width: 3, 
                    height: 3,
                    obstacle_type:
                ObstacleType::Pillar,
                },
                Obstacle { 
                    x: 31, 
                    y: 22, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },

                // Central side barriers
                Obstacle { 
                    x: 12, 
                    y: 12, 
                    width: 2, 
                    height: 5, 
                    obstacle_type:
                ObstacleType::Barrier,
                },
                Obstacle { 
                    x: 26, 
                    y: 12, 
                    width: 2, 
                    height: 5, 
                    obstacle_type:
                ObstacleType::Barrier,
                },

                // Smaller pillars
                Obstacle { 
                    x: 18, 
                    y: 5, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },
                Obstacle { 
                    x: 18, 
                    y: 23, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },
            ],

            spawn_points: vec! [
                SpawnPoint { x: 5, y: 5 },
                SpawnPoint { x: 34, y: 5 },
                SpawnPoint { x: 5, y: 24 },
                SpawnPoint { x: 34, y: 24 },
                SpawnPoint { x: 20, y: 5 },
                SpawnPoint { x: 20, y: 24 },
            ],

            waves: vec![
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type: 
                            EnemyType::Goblin,
                            amount: 3,
                            spawn_points: vec![0, 2, 4],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Goblin,
                            amount: 2,
                            spawn_points: vec![5],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Orc,
                            amount: 1,
                            spawn_points: vec![0, 5],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Orc,
                            amount: 2,
                            spawn_points:vec![0, 5],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Skeleton,
                            amount: 2,
                            spawn_points: vec![2, 4],
                        },
                    ],
                },
            ],
        },

        RoomTemplate {
            width: 30,
            height: 40,
            shape: RoomShape::Rectangle,
            doors: vec![
                Door {
                    direction: DoorDirection::North, 
                    room_type: RoomType::Treasure,
                },
                Door {
                    direction: DoorDirection::South, 
                    room_type: RoomType::Rest,
                },
                Door {
                    direction: DoorDirection::East,
                    room_type: RoomType::Combat,
                },
                Door {
                    direction: DoorDirection::West,
                    room_type: RoomType::Combat,
                },   
            ],
            obstacles: vec![
                // Upper pillars
                Obstacle { 
                    x: 5, 
                    y: 7, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar
                },
                Obstacle { 
                    x: 22, 
                    y: 7, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },

                // Central barriers
                Obstacle { 
                    x: 9, 
                    y: 17, 
                    width: 3, 
                    height: 6, 
                    obstacle_type:
                ObstacleType::Barrier,
                },
                Obstacle { 
                    x: 9, 
                    y: 17, 
                    width: 3, 
                    height: 6, 
                    obstacle_type:
                ObstacleType::Barrier,
                },

                // Lower pillars
                Obstacle { 
                    x: 5, 
                    y: 30, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },
                Obstacle { 
                    x: 22, 
                    y: 30, 
                    width: 3, 
                    height: 3, 
                    obstacle_type:
                ObstacleType::Pillar,
                },
            ],

            spawn_points: vec![
                SpawnPoint { x: 5, y: 5 },
                SpawnPoint { x: 24, y: 5 },
                SpawnPoint { x: 5, y: 34 },
                SpawnPoint { x: 24, y: 34 },
                SpawnPoint { x: 15, y: 34 },
                SpawnPoint { x: 15, y: 29 },
            ],

            waves: vec![
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Skeleton,
                            amount: 2,
                            spawn_points: vec![0, 1],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Kobold,
                            amount: 2,
                            spawn_points: vec![2, 3],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type: EnemyType::Orc,
                            amount: 2,
                            spawn_points:vec![4, 5,],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Goblin,
                            amount: 2,
                            spawn_points: vec![4, 5],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Orc,
                            amount: 2,
                            spawn_points: vec![1, 4],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Skeleton,
                            amount: 2,
                            spawn_points: vec![2, 5],
                        },
                    ],
                },
            ],
        },

        RoomTemplate {
            width: 40,
            height: 30,
            shape: RoomShape::Rectangle,
            doors: vec![
                Door {
                    direction: DoorDirection::North, 
                    room_type: RoomType::Treasure,
                },
                Door {
                    direction: DoorDirection::South, 
                    room_type: RoomType::Rest,
                },
                Door {
                    direction: DoorDirection::East,
                    room_type: RoomType::Combat,
                },
                Door {
                    direction: DoorDirection::West,
                    room_type: RoomType::Combat,
                },   
            ],
            obstacles: vec![
                // Upper pits
                Obstacle {
                    x:6,
                    y:7,
                    width: 7,
                    height: 5,
                    obstacle_type:
                ObstacleType::Pit,
                },
                Obstacle {
                    x: 27,
                    y: 7,
                    width: 7,
                    height: 5,
                    obstacle_type:
                ObstacleType::Pit
                },

                // Lower pits
                Obstacle {
                    x: 6,
                    y: 18,
                    width: 7,
                    height: 5,
                    obstacle_type:
                ObstacleType::Pit,
                },
                Obstacle {
                    x: 27,
                    y: 18,
                    width: 7,
                    height: 5,
                    obstacle_type:
                ObstacleType::Pit,
                },

                // Central pillars
                Obstacle {
                    x: 18,
                    y: 8,
                    width: 3,
                    height: 3,
                    obstacle_type:
                ObstacleType::Pillar
                },
                Obstacle {
                    x: 18,
                    y: 19,
                    width: 3,
                    height: 3,
                    obstacle_type:
                ObstacleType::Pillar,
                },
            ],

            spawn_points: vec![
                SpawnPoint { x: 3, y: 3 },
                SpawnPoint { x: 36, y: 3 },
                SpawnPoint { x: 3, y: 25 },
                SpawnPoint { x: 36, y: 25 },
                SpawnPoint { x: 14, y: 5 },
                SpawnPoint { x: 24, y: 5 },
                SpawnPoint { x: 14, y: 23 },
                SpawnPoint { x: 24, y: 23 },
            ],

            waves: vec![
                EnemyWave {
                    spawns: vec![
                        WaveSpawn{
                            enemy_type:
                            EnemyType::Kobold,
                            amount: 3,
                            spawn_points: vec![0, 1, 4],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Skeleton,
                            amount: 2,
                            spawn_points: vec![2, 3],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Wolf,
                            amount: 2,
                            spawn_points: vec![4, 5],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Orc,
                            amount: 2,
                            spawn_points: vec![4, 5],
                        },
                    ],
                },
                EnemyWave {
                    spawns: vec![
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Orc,
                            amount: 2,
                            spawn_points: vec![0, 7],
                        },
                        WaveSpawn{
                            enemy_type:
                            EnemyType::Wolf,
                            amount: 2,
                            spawn_points: vec![1, 6],
                        },
                        WaveSpawn {
                            enemy_type:
                            EnemyType::Skeleton,
                            amount: 2,
                            spawn_points: vec![2, 5],
                        },
                    ],
                },
            ],
        },

    ]);


    let mut room_index = rand::gen_range(0, combat_rooms.len());
    let mut selected_room = combat_rooms[room_index].clone();
    let mut current_room_number = 1;
    if let Some(destination) = &selected_destination {
        selected_room = select_room(destination, &combat_rooms);
    }
    let mut room_width = selected_room.width;
    let mut room_height = selected_room.height;
    let mut room_x = (dungeon_width - room_width) / 2;
    let mut room_y = (dungeon_height - room_height) / 2;
    //let room_x = rand::gen_range(0,dungeon_width - room_width + 1);
    //let room_y = rand::gen_range(0,dungeon_height - room_height + 1);

    let mut door_positions = generate_room(
        &mut dungeon, 
        room_x, 
        room_y, 
        room_width, 
        room_height,
        &selected_room.shape,
        &selected_room.doors,
    );

    generate_obstacles(
        &mut dungeon, 
        room_x, 
        room_y,
        &selected_room.obstacles,
    );

    fn is_solid_tile(
        dungeon: &Vec<Vec<i32>>,
        tile_x: usize,
        tile_y: usize,
    ) -> bool {
        dungeon[tile_y][tile_x] == 2 || 
        dungeon[tile_y][tile_x] == 3 ||
        dungeon[tile_y][tile_x] == 4
    }

    fn is_pit_tile(
        dungeon: &Vec<Vec<i32>>,
        tile_x: usize,
        tile_y: usize,
    ) -> bool {
        dungeon[tile_y][tile_x] == 5
    }

    fn check_pit_collison(
        dungeon: &Vec<Vec<i32>>,
        player_x: f32,
        player_y: f32,
        tile_size: f32,
    ) -> bool {
        let foot_y = player_y + 120.0;

        let start_x = (player_x / tile_size) as usize;
        let end_x = ((player_x + 127.0) / tile_size) as usize;

        let tile_y = (foot_y / tile_size) as usize;

        for tile_x in start_x..=end_x {

            if tile_y < dungeon.len() 
            && tile_x < dungeon[0].len()
            && is_pit_tile(dungeon, tile_x, tile_y)
            {
                return true;
            }
        }
        false
    }

    fn check_collision(
        dungeon: &Vec<Vec<i32>>,
        player_x: f32,
        player_y: f32,
        player_size: f32,
        tile_size: f32,
    ) -> bool {
        let corners = [
            (player_x, player_y),
            (player_x + player_size, player_y),
            (player_x, player_y + player_size),
            (player_x +player_size, player_y + player_size),
        ];

        for (x, y) in corners {
            let tile_x = (x / tile_size) as usize;
            let tile_y = (y / tile_size) as usize;

            if tile_y >= dungeon.len() || tile_x >= dungeon[0].len() {
                return true;
            }

            if is_solid_tile(dungeon, tile_x, tile_y) {
                return true;
            }
        }

        false
    }

    player_x = (room_x as f32 + room_width as f32 / 2.0) * tile_size - 64.0;
    player_y = (room_y as f32 + room_height as f32 / 2.0) * tile_size - 64.0;

    //spawn_enemies(
        //&mut enemies,
        //&selected_room.spawn_points,
        //room_x,
        //room_y,
        //tile_size,
    //);

    //enemies.push(Enemy {
        //x: (room_x as f32 + 3.0) * tile_size,
        //y: (room_y as f32 + 3.0) * tile_size,
        //spawn_x: (room_x as f32 + 3.0) * tile_size,
        //spawn_y: ( room_y as f32 + 3.0) * tile_size,
        //health: 30,
        //speed: 100.0,
        //attack_cooldown: 0.0,
        //max_health: 30,
        //knockback_velocity: vec2(0.0, 0.0),
        //knockback_timer: 0.0,
        //knockback_resistance: 1.0,
    //});

    //enemies.push(Enemy {
        //x: (room_x as f32 + 8.0) * tile_size,
        //y: (room_y as f32 + 8.0) * tile_size,
        //spawn_x: (room_x as f32 + 8.0) * tile_size,
        //spawn_y: (room_y as f32 + 8.0) * tile_size,
        //health: 60,
        //speed: 100.0,
        //attack_cooldown: 0.0,
        //max_health: 60,
        //knockback_velocity: vec2(0.0, 0.0),
        //knockback_timer: 0.0,
        //knockback_resistance: 1.0,
    //});

    let mut spawn_x = player_x;
    let mut spawn_y = player_y;

    loop {

        invincibility_timer = (invincibility_timer - get_frame_time()).max(0.0);

        if damage_cooldown > 0.0 {
            damage_cooldown -= get_frame_time();

            if damage_cooldown < 0.0 {
                damage_cooldown = 0.0;
            }
        }
        clear_background(BLACK);

        if game_over {
            set_default_camera();
        }

        if player_attack_cooldown > 0.0 {
            player_attack_cooldown -= get_frame_time();

            if player_attack_cooldown < 0.0 {
                player_attack_cooldown = 0.0;
            }
        }

        let attack_pressed =
        is_key_pressed(KeyCode::Space) || 
        is_mouse_button_pressed(MouseButton::Left);

        if !game_over {

        let mut move_x = 0.0;
        let mut move_y = 0.0;

        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            move_y -= 1.0;
        }

        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            move_y += 1.0;
            
        }

        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            move_x -= 1.0;
            player_facing_left = true;
        }

        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_x += 1.0;
            player_facing_left = false;
        }

        let movement = vec2(move_x, move_y).normalize_or_zero() * player_speed * get_frame_time();

        let next_x = player_x + movement.x;

        if !check_collision(&dungeon, next_x, player_y, 128.0, tile_size) {
            player_x = next_x;
        }
    

        let next_y = player_y + movement.y;

        if !check_collision(&dungeon, player_x, next_y, 128.0, tile_size) {
            player_y = next_y;
        }

        if knockback_timer > 0.0 {
            knockback_timer -= get_frame_time();

            let knockback_movement = knockback_velocity * get_frame_time();

            let next_x = player_x + knockback_movement.x;

            if !check_collision(&dungeon, next_x, player_y, 128.0, tile_size) {
                player_x = next_x;
            }

            let next_y = player_y + knockback_movement.y;

            if !check_collision(&dungeon, player_x, next_y, 128.0, tile_size) {
                player_y = next_y;
            }
        }

        if encounter_complete {
            for door in &door_positions {
                let door_x = door.x as f32 * tile_size + tile_size / 2.0;
                let door_y = door.y as f32 * tile_size + tile_size / 2.0;

                let player_center_x = player_x + 64.0;
                let player_center_y = player_y + 64.0;

                let distance = vec2(
                    door_x - player_center_x,
                    door_y - player_center_y,
                ).length();

                if distance < 70.0 {
                    selected_destination = Some(door.room_type.clone());
                    room_transition = true;
                    println!("Door selected");
                }
            }
        }

        if room_transition {
            if let Some(destination) = selected_destination.take() {
                current_room_number += 1;
                
                selected_room = select_room(&destination, &combat_rooms);

                room_width = selected_room.width;
                room_height = selected_room.height;

                room_x = (dungeon_width - room_width) / 2;
                room_y = (dungeon_height - room_height) / 2;

                dungeon = vec![vec![0; dungeon_width]; dungeon_height];

                door_positions = generate_room(
                    &mut dungeon,
                    room_x,
                    room_y,
                    room_width,
                    room_height,
                    &selected_room.shape,
                    &selected_room.doors,
                );
                generate_obstacles(
                    &mut dungeon, 
                    room_x, 
                    room_y,
                    &selected_room.obstacles,
                );

                enemies.clear();

                current_wave = 0;
                wave_started = false;
                encounter_complete = false;

                room_transition = false;

                player_x = (room_x as f32 + room_width as f32 / 2.0) * tile_size - 64.0;
                player_y = (room_y as f32 + room_height as f32 / 2.0) * tile_size - 64.0;

                spawn_x = player_x;
                spawn_y = player_y;
            }

            room_transition = false;
        }

        let on_pit = check_pit_collison(
            &dungeon,
            player_x,
            player_y,
            tile_size,
        );

        if on_pit && can_take_pit_damage && damage_cooldown <= 0.0 {
            player_health = (player_health - 10).max(0);
            damage_cooldown = 1.0;
            can_take_pit_damage = false;
        }

        if !on_pit && damage_cooldown <= 0.0 {
            can_take_pit_damage = true;
        }

        was_on_pit = on_pit;

        if player_health <= 0 {
            game_over = true;
        }

        let view_width = screen_width();
        let view_height = screen_height();

        camera.zoom = vec2(
            2.0 / view_width,
            2.0 / view_height,
        );

        let half_view_width = view_width / 2.0;
        let half_view_height = view_height / 2.0;

        let world_width = dungeon_width as f32 * tile_size;
        let world_height = dungeon_height as f32 * tile_size;

        let camera_x = if world_width > view_width {
            (player_x + 32.0).clamp(half_view_width, world_width - half_view_width,)
        } else {
            world_width / 2.0
        };

        let camera_y = if world_height > view_height {
            (player_y + 32.0).clamp(half_view_height, world_height - half_view_height,)
        } else {
            world_height / 2.0
        };

        camera.target = vec2(camera_x, camera_y);

        set_camera(&camera);

        for y in 0..dungeon_height {
            for x in 0..dungeon_width {

                let tile_color = match dungeon[y][x] {
                    0 => BLACK,
                    1 => GRAY,
                    2 => DARKGRAY,
                    3 => Color::new(0.35, 0.30, 0.25, 1.0),
                    4 => Color::new(0.25, 0.35, 0.45, 1.0),
                    5 => Color::new(0.08, 0.08, 0.12, 1.0),
                    _ => BLACK,
                };

                draw_rectangle(
                    x as f32 * tile_size,
                    y as f32 * tile_size,
                    tile_size,
                    tile_size,
                    tile_color,
                );

                draw_rectangle_lines(
                    x as f32 * tile_size,
                    y as f32 * tile_size,
                    tile_size,
                    tile_size,
                    1.0,
                    DARKGRAY,
                );
            }
        }

        for door in  &door_positions {
            let door_color = get_room_color(&door.room_type);

            draw_rectangle(
                door.x as f32 * tile_size,
                door.y as f32 * tile_size,
                tile_size,
                tile_size,
                door_color,
            );
        }

        //draw_text("Can Speedy Peedy deal a bagiggle wiggle do giggles in spiggle spoo giggles?", 20.0, 20.0, 30.0, WHITE);
        
        let player_color = if invincibility_timer > 0.0
        && (get_time() * 12.0) as i32 % 2 == 0 {
            RED
        } else {
            WHITE
        };
        draw_texture_ex(
            &player_texture,
            player_x,
            player_y,
            if damage_cooldown > 0.0 && (damage_cooldown * 10.0) as i32 % 2 == 0 {
                RED
            } else {
                player_color
            },
            DrawTextureParams {
                dest_size: Some(vec2(128.0, 128.0)),
                flip_x: player_facing_left,
                ..Default::default()
            },
        );

        if attack_pressed && !game_over && player_attack_cooldown <= 0.0 {
            player_attack_cooldown = 0.4;

            for enemy in &mut enemies {
                let distance_to_enemy = vec2(
                    (enemy.x + 32.0) - (player_x + 64.0),
                    (enemy.y + 32.0) - (player_y + 64.0),
                );

                if distance_to_enemy.length() <= player_attack_range {
                    enemy.health -= player_damage;
                    
                let knockback_direction = vec2(
                    (enemy.x + 32.0) - (player_x + 64.0),
                    (enemy.y + 32.0) - (player_y + 64.0),
                ).normalize_or_zero();

                enemy.knockback_velocity = knockback_direction * 600.0 / enemy.knockback_resistance;
                enemy.knockback_timer = 0.2;
                }
            }


            enemies.retain(|enemy|enemy.health > 0);
        }

        if !wave_started && ! encounter_complete {
            if let Some(wave) = selected_room.waves.get(current_wave) {
                spawn_wave(
                    &mut enemies,
                    wave,
                    &dungeon,
                    &selected_room.spawn_points,
                    room_x,
                    room_y,
                    tile_size,
                );

                wave_started = true;
            } else {
                encounter_complete = true;
            }
        }

        if wave_started && enemies.is_empty() {
            current_wave += 1;
            wave_started = false;

            if current_wave >= selected_room.waves.len() {
                encounter_complete = true;
            }
        }

        let enemy_positions: Vec<Vec2> = enemies
        .iter()
        .map(|enemy| vec2(enemy.x, enemy.y))
        .collect();

        if !game_over {
            for (index, enemy) in enemies.iter_mut().enumerate() {

                if enemy.attack_cooldown > 0.0 {
                    enemy.attack_cooldown -= get_frame_time();

                    if enemy.attack_cooldown < 0.0 {
                        enemy.attack_cooldown = 0.0;
                    }
                }
                let distance_to_player = vec2(
                    (player_x + 64.0) - (enemy.x + 32.0),
                    (player_y + 64.0) - (enemy.y + 32.0),
                );

                let distance = distance_to_player.length();

                if distance <= 120.0 && enemy.attack_cooldown <= 0.0 && invincibility_timer <= 0.0 {
                    player_health = (player_health - 10).max(0);
                    invincibility_timer = 1.0;
                    enemy.attack_cooldown = 1.5;

                    let knockback_direction = vec2(
                        (player_x + 64.0) - (enemy.x + 32.0),
                        (player_y + 64.0) - (enemy.y + 32.0),
                    ).normalize_or_zero();

                    knockback_velocity = knockback_direction * knockback_strength;
                    knockback_timer = 0.2;

                    if player_health <= 0 {
                        game_over = true;
                    }
                }

                let enemy_direction = if distance > 120.0 {

                    distance_to_player.normalize_or_zero()
                } else {
                    vec2(0.0, 0.0)
                };


                    let mut seperation = vec2(0.0, 0.0);

                    for (other_index, other_position) in enemy_positions.iter().enumerate() {
                        if index == other_index {
                            continue;
                        }

                        let distance = vec2(enemy.x, enemy.y) - *other_position;
                        let distance_length = distance.length();

                        if distance_length > 0.0 && distance_length < 100.0 {
                            seperation+= distance.normalize() * (100.0 - distance_length) / 100.0;
                        }
                    }
                
                let combined_direction = (enemy_direction + seperation * 1.5).normalize_or_zero();
                let movement = combined_direction * enemy.speed * get_frame_time();

                if enemy.knockback_timer > 0.0 {
                    enemy.knockback_timer -= get_frame_time();

                    let knockback_movement = enemy.knockback_velocity * get_frame_time();

                    let next_x = enemy.x + knockback_movement.x;

                    if !check_collision(&dungeon, next_x, enemy.y, 63.0, tile_size) {
                        enemy.x = next_x;
                    }

                    let next_y = enemy.y + knockback_movement.y;

                    if !check_collision(&dungeon, enemy.x, next_y, 63.0, tile_size) {
                        enemy.y = next_y;
                    }
                }

                let next_x = enemy.x + movement.x;

                if !check_collision(&dungeon, next_x, enemy.y, 63.0, tile_size) {
                    enemy.x = next_x;
                }

                let next_y = enemy.y + movement.y;

                if !check_collision(&dungeon, enemy.x, next_y, 63.0, tile_size) {
                    enemy.y = next_y;
                }
            }
        }

        for enemy in &enemies {

            let health_percentage = enemy.health as f32 / enemy.max_health as f32;
            let health_color = if health_percentage > 0.5 {
                let t = (health_percentage - 0.5) * 2.0;

                Color::new(
                    1.0 - t,
                    1.0,
                    0.0,
                    1.0,
                )
            } else {
                let t = health_percentage * 2.0;
                
                Color::new(
                    1.0,
                    t,
                    0.0,
                    1.0,
                )
            };


            draw_rectangle(
                enemy.x,
                enemy.y - 12.0,
                64.0 * health_percentage,
                6.0,
                health_color,
            );

            draw_rectangle_lines(
                enemy.x,
                enemy.y - 12.0,
                64.0,
                6.0,
                1.0,
                BLACK,
            );

            draw_rectangle(
                enemy.x,
                enemy.y - 12.0,
                64.0 * health_percentage,
                6.0,
                health_color,
            );

            draw_rectangle(
                enemy.x,
                enemy.y,
                64.0,
                64.0,
                RED,
            );
        }
    }
        set_default_camera();

        // Health bar background
        draw_rectangle(
            20.0,
            20.0,
            200.0,
            25.0,
            DARKGRAY,
        );
        
        // Calculate health bar width
        let health_width = 200.0 * (player_health as f32 / 100.0);

        // Health bar fill
         draw_rectangle(
            20.0,
            20.0,
            health_width,
            25.0,
            GREEN,
         );

        draw_text(
            &format!("Health: {}",
        player_health),
            20.0,
            68.0,
            22.0,
            WHITE,
        );

        if !encounter_complete {
            draw_text(
                &format!(
                    "Wave {} / {}",
                    current_wave,
                    selected_room.waves.len()
                ),
                20.0,
                128.0,
                22.0,
                WHITE,
            );
        } else {
            draw_text(
                "ROOM CLEARED!",
                20.0,
                128.0,
                22.0,
                GREEN,
            );
        }

        draw_text(
            &format!("Enemies Remaining: {}",
            enemies.len()),
            20.0,
            158.0,
            22.0,
            WHITE,
        );

        if game_over {
            draw_text(
                "RUN OVER",
                screen_width() / 2.0 - 150.0,
                screen_height() / 2.0,
                50.0,
                RED,
            );

            draw_text(
                "Press R to restart",
                screen_width() / 2.0 - 150.0,
                screen_height() / 2.0 + 50.0,
                30.0,
                WHITE,
            );

            if is_key_pressed(KeyCode::R) {
                player_health = 100;
                player_x = spawn_x;
                player_y = spawn_y;
                was_on_pit = false;
                enemies.clear();

                current_wave = 0;
                wave_started = false;
                encounter_complete = false;
                game_over = false;
                println!("Restarting game!");
            }
        }

        draw_text(
            &format!("Room: {}", current_room_number),
            20.0,
            98.0,
            22.0,
            WHITE,
        );

        next_frame().await;

    }
}

#[derive(Clone)]
enum RoomShape {
    Rectangle,
    Square,
    Circular,
    Irregular,
}

#[derive(Clone)]
enum DoorDirection {
    North,
    South,
    East,
    West,
}

#[derive(Clone)]
enum RoomType {
    Combat,
    Treasure,
    Rest,
    Boss,
}

#[derive(Clone)]
struct Door {
    direction: DoorDirection,
    room_type: RoomType,
}

#[derive(Clone)]
struct DoorPosition {
    x: usize,
    y: usize,
    room_type: RoomType,
}

#[derive(Clone)]
struct RoomTemplate {
    width: usize,
    height: usize,
    shape: RoomShape,
    doors: Vec<Door>,
    obstacles: Vec<Obstacle>,
    spawn_points: Vec<SpawnPoint>,
    waves: Vec<EnemyWave>,
}

struct Enemy {
    x: f32,
    y: f32,
    spawn_x: f32,
    spawn_y: f32,
    health: i32,
    speed: f32,
    attack_cooldown: f32,
    max_health: i32,
    knockback_velocity: Vec2,
    knockback_timer: f32,
    knockback_resistance: f32,
}

#[derive(Clone)]
enum ObstacleType {
    Pillar,
    Barrier,
    Pit,
}

#[derive(Clone)]
enum EnemyType {
    Goblin,
    Orc,
    Skeleton,
    Kobold,
    Wolf,
    Gremlin,
    Zombie,
}

#[derive(Clone)]
struct WaveSpawn {
    enemy_type: EnemyType,
    amount: usize,
    spawn_points: Vec<usize>,
}

#[derive(Clone)]
struct EnemyWave {
    spawns: Vec<WaveSpawn>,
}

#[derive(Clone)]
struct Obstacle {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    obstacle_type: ObstacleType,
}

#[derive(Clone)]
struct SpawnPoint {
    x: usize,
    y: usize,
}

fn select_room(
    room_type: &RoomType,
    combat_rooms: &[RoomTemplate]
) -> RoomTemplate {
    match room_type {
        RoomType::Combat => {
            let index = rand::gen_range(0, combat_rooms.len());


            combat_rooms[index].clone()
        }
        RoomType::Treasure => {
            let index = rand::gen_range(0, combat_rooms.len());

            combat_rooms[index].clone()
        }
        RoomType::Rest => {
            let index = rand::gen_range(0, combat_rooms.len());

            combat_rooms[index].clone()
        }
        RoomType::Boss => {
            let index = rand::gen_range(0, combat_rooms.len());

            combat_rooms[index].clone()
        }
    }
}
fn get_room_color(room_type: &RoomType) -> Color {
    match room_type {
        RoomType::Combat => RED,
        RoomType::Treasure => GOLD,
        RoomType::Rest => GREEN,
        RoomType::Boss => BLUE,
    }
}


fn get_enemy_stats(enemy_type: &EnemyType) -> (i32, f32, f32) {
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

fn spawn_enemies(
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

fn spawn_wave(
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

fn generate_room(
    dungeon: &mut Vec<Vec<i32>>,
    start_x: usize,
    start_y: usize,
    room_width: usize,
    room_height: usize,
    room_shape: &RoomShape,
    room_doors: &[Door],
) -> Vec<DoorPosition> {


let (room_width, room_height) = match room_shape {
    RoomShape::Rectangle => (room_width, room_height),
    RoomShape::Square => {
        let size = room_width.min(room_height);
        (size, size)
    }
    RoomShape::Circular => (room_width, room_height),
    RoomShape::Irregular => (room_width, room_height),
};

for y in start_y..start_y + room_height {
        for x in start_x..start_x + room_width {
            let center_x = room_width as f32 / 2.0;
            let center_y = room_height as f32 / 2.0;

            let distance_x = (x as f32 + 0.5) - (start_x as f32 + center_x);
            let distance_y = (y as f32 + 0.5) - (start_y as f32 + center_y);

            let distance = (distance_x * distance_x + distance_y * distance_y).sqrt();

            if matches!(room_shape, RoomShape::Circular) {
                let radius = center_x.min(center_y) - 0.5;

                if distance <= radius {
                    if distance >= radius -1.0 {
                        dungeon[y][x] = 2;
                    } else {
                        dungeon[y][x] = 1;
                    }
                }
            }
            else if y == start_y || y == start_y + room_height - 1 || x == start_x || x == start_x + room_width - 1 {
                dungeon[y][x] = 2;
            } else {
                dungeon[y][x] = 1;
            }
        }
    }

    //let door_y = if matches!(room_shape, RoomShape::Circular) {
        //start_y + room_height - 2
    //} else {
        //start_y + room_height - 1
    //};

    let mut door_positions: Vec<DoorPosition> = Vec::new();

    for door in room_doors {
        match &door.direction {
            DoorDirection::North => {
                door_positions.push(DoorPosition {
                    x: start_x + room_width / 2,
                    y: start_y,
                    room_type: door.room_type.clone(),
                });
                dungeon[start_y][start_x + room_width / 2] = 1;
                dungeon[start_y][start_x + room_width / 2 - 1] = 1;
                dungeon[start_y][start_x + room_width / 2 + 1] = 1;
            }
            DoorDirection::South => {
                let door_y = if matches! (room_shape, RoomShape::Circular) {
                    start_y + room_height - 2
                } else {
                    start_y + room_height - 1
                };
                
                door_positions.push(DoorPosition {
                    x: start_x + room_width / 2,
                    y: door_y,
                    room_type: door.room_type.clone(),
                });

                dungeon[door_y][start_x + room_width / 2] = 1;
                dungeon[door_y][start_x + room_width / 2 - 1] = 1;
                dungeon[door_y][start_x + room_width / 2 + 1] = 1;
            }

                
            DoorDirection::East =>{
                door_positions.push(DoorPosition {
                    x: start_x + room_width - 1,
                    y: start_y + room_height / 2,
                    room_type: door.room_type.clone(),
                });
                dungeon[start_y + room_height / 2][start_x + room_width - 1] = 1;
                dungeon[start_y + room_height / 2 - 1][start_x + room_width - 1] = 1;
                dungeon[start_y + room_height / 2 + 1][start_x + room_width - 1] = 1;
            }
            DoorDirection::West => {
                door_positions.push(DoorPosition {
                    x: start_x,
                    y: start_y + room_height / 2,
                    room_type: door.room_type.clone(),
                });
                dungeon[start_y + room_height / 2][start_x] = 1;
                dungeon[start_y + room_height / 2 - 1][start_x] = 1;
                dungeon[start_y + room_height / 2 + 1][start_x] = 1;
            }
        } 
    }
    door_positions

    //for &door_direction in room_doors {

        //dungeon[door_y][door_x] = 1; //create a door in the dungeon
    //}
}

fn generate_obstacles(
    dungeon: &mut Vec<Vec<i32>>, 
    room_x: usize,
    room_y: usize,
    obstacles: &[Obstacle],
) {
    for obstacle in obstacles {
        let start_x = room_x + obstacle.x;
        let start_y = room_y + obstacle.y;

        for y in start_y..start_y + obstacle.height{

            for x in start_x..start_x + obstacle.width {
                dungeon[y][x] = match
                obstacle.obstacle_type {
                    ObstacleType::Pillar => 3,
                    ObstacleType::Barrier => 4,
                    ObstacleType::Pit => 5,
                }
            }
        }
    }
}
