use macroquad::math::EulerRot::XZY;
use macroquad::prelude::*;
use std::env;
use std::path::PathBuf;
use std::thread::current;

mod collision;
mod rooms;
mod enemies;
mod player;
mod dungeon;
mod loot;

use loot::create_starting_weapon;

use dungeon::Dungeon;

use rooms::{
    Door, DoorDirection, DoorPosition, EnemyType, EnemyWave,
    generate_obstacles, generate_room, get_room_color, Obstacle, ObstacleType, RoomShape,
     RoomTemplate, RoomType, select_room, SpawnPoint, WaveSpawn,
};

use enemies::{
    Enemy, get_enemy_stats, spawn_enemies, spawn_wave
};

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
    let mut inventory = loot::Inventory::new();
    let shop_stock = loot::create_shop_stock();
    let mut shop_open = false;
    let mut pending_purchase: Option<usize> = None;
    let mut inventory_open = false;
    let mut shop_message = String::new();
    let mut shop_message_timer = 0.0;
    let mut equipped_weapon = create_starting_weapon();
    inventory.add_weapon(equipped_weapon.clone());
    let mut loot_drops: Vec<loot::LootDrop> = Vec::new();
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
    let floor_texture = load_texture("assets/environments/kingdom/dungeontile1.png").await.unwrap();
    floor_texture.set_filter(FilterMode::Nearest);
    let moss_texture = load_texture("assets/environments/kingdom/moss_dungeon_tile.png").await.unwrap();
    moss_texture.set_filter(FilterMode::Nearest);
    let cracked_texture = load_texture("assets/environments/kingdom/cracked_dungeon_tile.png").await.unwrap();
    cracked_texture.set_filter(FilterMode::Nearest);
    let tile_size: f32 = 64.0;
    let dungeon_width: usize = 100;
    let dungeon_height: usize = 100;
    let mut dungeon = vec![vec![0; dungeon_width]; dungeon_height];
    //let mut moss_tiles = vec![vec![false; dungeon_width]; dungeon_height];
    let mut was_on_pit = false;
    let mut can_take_pit_damage = true;
    let mut enemies:Vec<Enemy> = Vec::new();
    let mut current_wave = 0;
    let mut wave_started = false;
    let mut encounter_complete = false;
    let mut player_attack_cooldown = 0.0;
    let mut knockback_velocity = vec2(0.0, 0.0);
    let knockback_strength = 700.0;
    let mut knockback_timer = 0.0;
    let mut invincibility_timer = 0.0;
    let mut selected_destination: Option<(RoomType, DoorDirection)> = None;
    let mut room_transition = false;
    let mut room_transition_cooldown = 0.0;



    let combat_rooms: Vec<RoomTemplate> = Vec::from([
        RoomTemplate {
            width: 40,
            height: 30,
            shape: RoomShape::Rectangle,
            doors: vec![
                Door {
                    direction: DoorDirection::North, 
                    room_type: RoomType::Shop,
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
                    room_type: RoomType::Shop,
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
                    room_type: RoomType::Shop,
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

    let shop_rooms: Vec<RoomTemplate> = Vec::from([
        RoomTemplate {
            width: 30,
            height: 30,
            shape: RoomShape::Rectangle,

            doors: vec![
                Door {
                    direction: DoorDirection::North,
                    room_type: RoomType::Combat,
                },
                Door {
                    direction: DoorDirection::South,
                    room_type: RoomType::Combat,
                },
            ],

            obstacles: vec![
                Obstacle {
                    x: 12,
                    y: 8,
                    width: 6,
                    height: 2,
                    obstacle_type: ObstacleType::Barrier,
                },
            ],

            spawn_points: vec![
                SpawnPoint { x: 15, y: 12 },
            ],

            waves: vec![],
        },
    ]);


    let mut room_index = rand::gen_range(0, combat_rooms.len());
    let mut selected_room = combat_rooms[room_index].clone();
    let mut current_room_number = 1;
    if let Some((destination, _direction)) = &selected_destination {
        selected_room = select_room(destination, &combat_rooms, &shop_rooms);
    }
    let mut room_width = selected_room.width;
    let mut room_height = selected_room.height;
    let mut room_x = (dungeon_width - room_width) / 2;
    let mut room_y = (dungeon_height - room_height) / 2;
    
    let mut dungeon_data = Dungeon::new();

    dungeon_data.set_starting_room(
        RoomType::Combat,
        selected_room.clone(),
        room_x,
        room_y,
    );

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

    for y in 0..dungeon_height {
        for x in 0..dungeon_width {
            if dungeon[y][x] == 1 {
                let roll = rand::gen_range(0, 100);
                
                if roll < 15 {
                    dungeon[y][x] = 6;
                } else if roll < 30 {
                    dungeon[y][x] = 7;
                }  
            }
        }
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

        room_transition_cooldown = (room_transition_cooldown - get_frame_time()).max(0.0);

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

        if shop_message_timer > 0.0 {
            shop_message_timer -= get_frame_time();

            if shop_message_timer <= 0.0 {
                shop_message.clear();
            }
        }

        let attack_pressed =
        is_key_pressed(KeyCode::Space) || 
        is_mouse_button_pressed(MouseButton::Left);

        if !game_over {

        

        if encounter_complete && room_transition_cooldown <= 0.0{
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
                    selected_destination = Some((
                        door.room_type.clone(),
                        door.direction.clone(),
                    ));
                    room_transition = true;
                    println!("Door selected");
                }
            }
        }

        if room_transition {
            if let Some((destination, direction)) = selected_destination.take() {
                current_room_number += 1;

                let from_room_id = dungeon_data.current_room_id;

                if encounter_complete {
                    dungeon_data.complete_encounter(from_room_id);
                }

                if let Some(room) = dungeon_data.get_room_mut(from_room_id) {
                    room.current_wave = current_wave;
                    room.wave_started = wave_started;
                    room.enemies = enemies.clone();
                    room.loot_drops = loot_drops.clone();
                }

                let existing_room_id = dungeon_data.get_connected_room(
                    from_room_id,
                    &direction,
                );

                if let Some(room_id) = existing_room_id {
                    // Load an existing room
                    dungeon_data.enter_room(room_id);

                    let saved_room = dungeon_data.get_room(room_id).unwrap().clone();

                    selected_room = saved_room.template;
                    room_x = saved_room.x;
                    room_y = saved_room.y;
                    encounter_complete = saved_room.encounter_complete;
                    current_wave = saved_room.current_wave;
                    wave_started = saved_room.wave_started;
                    enemies = saved_room.enemies;
                    loot_drops = saved_room.loot_drops;
                
                } else {
                    // Generate and save a new room
                    encounter_complete = false;
                    selected_room = select_room(&destination, &combat_rooms, &shop_rooms);
                    enemies.clear();
                    loot_drops.clear();

                    current_wave = 0;
                    wave_started = false;

                    room_width = selected_room.width;
                    room_height = selected_room.height;

                    room_x = (dungeon_width - room_width) / 2;
                    room_y = (dungeon_height - room_height) / 2;

                    let new_room_id = dungeon_data.create_room(
                        destination.clone(),
                        selected_room.clone(),
                        room_x,
                        room_y,
                    );

                    dungeon_data.connect_rooms(
                        from_room_id,
                        new_room_id,
                        direction.clone(),
                    );

                    dungeon_data.enter_room(new_room_id);
                }

            
                room_width = selected_room.width;
                room_height = selected_room.height;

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

                for y in 0..dungeon_height {
                    for x in 0..dungeon_width {
                        if dungeon[y][x] == 1 {
                        let roll = rand::gen_range(0, 100);
                            
                            if roll < 15 {
                                dungeon[y][x] = 6;
                            } else if roll < 30 {
                                dungeon[y][x] = 7;
                            }
                        }
                    }
                }

                generate_obstacles(
                    &mut dungeon, 
                    room_x, 
                    room_y,
                    &selected_room.obstacles,
                );

                // Position player at the entrance opposite the direction entered
                let entrance_direction = match &direction {
                    DoorDirection::North => DoorDirection::South,
                    DoorDirection::South => DoorDirection::North,
                    DoorDirection::East => DoorDirection::West,
                    DoorDirection::West => DoorDirection::East,
                };

                if let Some(entrance) = door_positions.iter().find(
                    |door| door.direction == entrance_direction
                ) {
                    player_x = (entrance.x as f32) * tile_size - 64.0;
                    player_y = (entrance.y as f32) * tile_size - 64.0;

                    match entrance_direction {
                        DoorDirection::North => player_y += tile_size,
                        DoorDirection::South => player_y -= tile_size,
                        DoorDirection::East => player_x -= tile_size,
                        DoorDirection::West => player_x += tile_size,
                    }
                }
                
                //match &direction {
                    //DoorDirection::North => {
                        //player_x = (room_x as f32 + room_width as f32 / 2.0)
                        //* tile_size - 64.0;
                        //player_y = (room_y + room_height - 1) as f32 
                        //* tile_size - 64.0;
                    //}
                    //DoorDirection::South => {
                        //player_x = (room_x as f32 + room_width as f32 / 2.0)
                        //* tile_size - 64.0;
                        //player_y = room_y as f32 
                        //* tile_size - 64.0;
                    //}
                    //DoorDirection::East => {
                        //player_x = room_x as f32 * tile_size - 64.0;
                        //player_y = (room_y as f32 + room_height as f32 / 2.0)
                        //* tile_size - 64.0;
                    //}
                    //DoorDirection::West => {
                        //player_x = (room_x + room_width - 1) as f32
                        //* tile_size - 64.0;
                        //player_y = (room_y as f32 + room_height as f32 / 2.0)
                        //* tile_size - 64.0;
                    //}
                //}

                spawn_x = player_x;
                spawn_y = player_y;
                room_transition_cooldown = 0.75;
            }

            let current_room = dungeon_data.get_room(dungeon_data.current_room_id).unwrap();

            if current_room.room_type == RoomType::Shop {
                println!("Entered shop!");
            }

            room_transition = false;
        }

        let on_pit = collision::check_pit_collision(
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

            player::move_player(
            &mut player_x,
            &mut player_y,
            player_speed,
            &mut player_facing_left,
            &dungeon,
            tile_size,
            &mut knockback_timer,
            knockback_velocity,
        );

        // Loot pickup
        for drop in &mut loot_drops {
            if !drop.collected {
                let distance = vec2(
                    (drop.x + 16.0) - (player_x + 64.0),
                    (drop.y + 16.0) - (player_y + 64.0),
                ).length();

                if distance < 60.0 {
                    inventory.add_item(drop.item.clone());
                    drop.collected = true;
                }
            }
        }

        let start_x = (((camera_x - half_view_width) / tile_size)
            .floor() as i32 - 2)
            .max(0) as usize;


        let end_x = (((camera_x + half_view_height) / tile_size)
            .ceil() as usize + 6)
            .min(dungeon_width);

        let start_y = (((camera_y - half_view_height) / tile_size)
            .floor() as i32 - 2)
            .max(0) as usize;

        let end_y = (((camera_y + half_view_height) / tile_size)
            .ceil() as usize + 6)
            .min(dungeon_height);

        for y in start_y..end_y {
            for x in start_x..end_x {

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

                if dungeon[y][x] == 1 {
                    draw_texture_ex(
                        &floor_texture,
                        x as f32 * tile_size,
                        y as f32 * tile_size,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(tile_size, tile_size)),
                            ..Default::default()
                        },
                    );
                } else if dungeon[y][x] == 6 {
                    draw_texture_ex(
                        &moss_texture,
                        x as f32 * tile_size,
                        y as f32 * tile_size,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(tile_size, tile_size)),
                            ..Default::default()
                        },
                    );
                } else if dungeon[y][x] == 7 {
                    draw_texture_ex(
                        &cracked_texture,
                        x as f32 * tile_size,
                        y as f32 * tile_size,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(tile_size, tile_size)),
                            ..Default::default()
                        },
                    );
                }
                else {
                    draw_rectangle(
                        x as f32 * tile_size,
                        y as f32 * tile_size,
                        tile_size,
                        tile_size,
                        tile_color,
                    );
                }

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
            player_attack_cooldown = equipped_weapon.attack_speed;

            for enemy in &mut enemies {
                let distance_to_enemy = vec2(
                    (enemy.x + 32.0) - (player_x + 64.0),
                    (enemy.y + 32.0) - (player_y + 64.0),
                );

                if distance_to_enemy.length() <= equipped_weapon.range {
                    enemy.health -= equipped_weapon.damage as i32;
                    
                let knockback_direction = vec2(
                    (enemy.x + 32.0) - (player_x + 64.0),
                    (enemy.y + 32.0) - (player_y + 64.0),
                ).normalize_or_zero();

                enemy.knockback_velocity = knockback_direction * equipped_weapon.knockback / enemy.knockback_resistance;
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

            if current_wave >= selected_room.waves.len() && !encounter_complete {
                encounter_complete = true;

                // Generate a test loot drop
                let test_item = loot::generate_loot();

                loot_drops.push(loot::LootDrop::new(
                    test_item,
                    player_x + 150.0,
                    player_y,
                ));
            }
        }

        let delta_time = get_frame_time();
        let enemy_positions: Vec<Vec2> = enemies
        .iter()
        .map(|enemy| vec2(enemy.x, enemy.y))
        .collect();

        if !game_over {
            for (index, enemy) in enemies.iter_mut().enumerate() {

                if enemy.attack_cooldown > 0.0 {
                    enemy.attack_cooldown -= delta_time;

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

                    let knockback_direction = distance_to_player.normalize_or_zero();

                    //let knockback_direction = vec2(
                        //(player_x + 64.0) - (enemy.x + 32.0),
                        //(player_y + 64.0) - (enemy.y + 32.0),
                    //).normalize_or_zero();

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
                        let distance_squared = distance.length_squared();

                        if distance_squared >= 10000.0 {
                            continue;
                        }

                        if distance_squared > 0.0 && distance_squared < 10000.0 {
                            let distance_length = distance_squared.sqrt();

                            seperation += distance / distance_length 
                            * (100.0 - distance_length) / 100.0;
                        }
                    }
                
                let combined_direction = (enemy_direction + seperation * 1.5).normalize_or_zero();
                let movement = combined_direction * enemy.speed * delta_time;

                if enemy.knockback_timer > 0.0 {
                    enemy.knockback_timer -= delta_time;

                    let knockback_movement = enemy.knockback_velocity * delta_time;

                    let next_x = enemy.x + knockback_movement.x;

                    if !collision::check_collision(&dungeon, next_x, enemy.y, 63.0, tile_size) {
                        enemy.x = next_x;
                    }

                    let next_y = enemy.y + knockback_movement.y;

                    if !collision::check_collision(&dungeon, enemy.x, next_y, 63.0, tile_size) {
                        enemy.y = next_y;
                    }
                } else {

                let next_x = enemy.x + movement.x;

                if !collision::check_collision(&dungeon, next_x, enemy.y, 63.0, tile_size) {
                    enemy.x = next_x;
                }

                let next_y = enemy.y + movement.y;

                if !collision::check_collision(&dungeon, enemy.x, next_y, 63.0, tile_size) {
                    enemy.y = next_y;
                }
            }
            }
        }

        for enemy in &enemies {

            if enemy.x + 64.0 < camera.target.x - screen_width() / 2.0
            || enemy.x > camera.target.x + screen_width() / 2.0
            || enemy.y + 64.0 < camera.target.y - screen_height() / 2.0
            || enemy.y > camera.target.y + screen_height() / 2.0
            {
                continue;
            }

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

        for drop in &loot_drops {
            if !drop.collected {
                draw_circle(
                    drop.x + 16.0,
                    drop.y + 16.0,
                    12.0,
                    GOLD,
                );
            }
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

        draw_text(
            &format!("Gold: {}", inventory.currency),
            20.0,
            188.0,
            22.0,
            GOLD,
        );

        if inventory_open {
            let panel_x = screen_width() / 2.0 - 300.0;
            let panel_y = screen_height() / 2.0 - 180.0;

            // Panel background
            draw_rectangle(
                panel_x,
                panel_y,
                400.0,
                360.0,
                DARKGRAY,
            );

            // Panel border
            draw_rectangle_lines(
                panel_x,
                panel_y,
                400.0,
                360.0,
                3.0,
                WHITE,
            );

            // Title
            draw_text(
                "Inventory",
                panel_x + 125.0,
                panel_y + 40.0,
                28.0,
                GOLD,
            );

            // Weapon List
            for (index, weapon) in inventory.weapons.iter().enumerate() {
                let weapon_y = panel_y + 100.0 + index as f32 * 40.0;

                let equipped = weapon.item.name == equipped_weapon.item.name;

                let weapon_text = if equipped {
                    format!("{} - EQUIPPED", weapon.item.name)
                } else {
                    format!("{} - {}", weapon.item.name, index + 1)
                };

                draw_text(
                    &weapon_text,
                    panel_x + 40.0,
                    weapon_y,
                    22.0,
                    if equipped { GOLD } else { WHITE },
                );
            }

            // Close instructions
            draw_text(
                "Press I to close",
                panel_x + 125.0,
                panel_y + 335.0,
                18.0,
                WHITE,
            );
        }

        if shop_open {
            draw_rectangle(
                screen_width() / 2.0 - 200.0,
                screen_height() / 2.0 - 150.0,
                400.0,
                300.0,
                DARKGRAY,
            );

            draw_text(
                "WEAPON SHOP",
                screen_width() / 2.0 - 100.0,
                screen_height() / 2.0 - 100.0,
                30.0,
                GOLD,
            );

            for (index, weapon) in shop_stock.iter().enumerate() {
                let item_y = screen_height() / 2.0 - 40.0 + index as f32 * 60.0;

                draw_text(
                    &format!("{} -{} Gold", weapon.item.name, weapon.item.value),
                    screen_width() / 2.0 - 170.0,
                    item_y,
                    22.0,
                    WHITE,
                );
            }

            draw_text(
                "Press E to close",
                screen_width() / 2.0 - 90.0,
                screen_height() / 2.0 + 120.0,
                18.0,
                WHITE,
            );
        }

        if let Some(index) = pending_purchase {
            if let Some(weapon) = shop_stock.get(index) {
                let panel_x = screen_width() / 2.0 - 200.0;
                let panel_y = screen_height() / 2.0 - 150.0;

                // Panel background
                draw_rectangle(
                    panel_x,
                    panel_y,
                    400.0,
                    300.0,
                    DARKGRAY,
                );

                // Panel outline
                draw_rectangle_lines(
                    panel_x,
                    panel_y,
                    400.0,
                    300.0,
                    3.0,
                    WHITE,
                );

                // Title
                draw_text (
                    "CONFIRM PURCHASE",
                    panel_x + 200.0 - measure_text("CONFIRM PURCHASE", None, 26, 1.0).width / 2.0,
                    panel_y + 40.0,
                    26.0,
                    GOLD,
                );

                // Weapon name and price
                let weapon_name = format!("{} - {} Gold", weapon.item.name, weapon.item.value);

                draw_text(
                    &format!("{} - {} Gold", weapon.item.name, weapon.item.value),
                    panel_x + 200.0 - measure_text(
                        &format!("{} - {} Gold", weapon.item.name, weapon.item.value),
                        None,
                        22,
                        1.0,
                    ).width / 2.0,
                    panel_y + 85.0,
                    22.0,
                    WHITE,
                );

                draw_text(
                    &format!("Damage: {}", weapon.damage),
                    panel_x + 200.0 - measure_text(
                        &format!("Damage: {}", weapon.damage),
                        None,
                        18,
                        1.0,
                    ).width / 2.0,
                    panel_y + 125.0,
                    18.0,
                    WHITE,
                );

                draw_text(
                    &format!("Attack Speed: {}", weapon.attack_speed),
                    panel_x + 200.0 - measure_text(
                        &format!("Attack Speed: {}", weapon.attack_speed),
                        None,
                        18,
                        1.0,
                    ).width / 2.0,
                    panel_y + 150.0,
                    18.0,
                    WHITE,
                );

                draw_text(
                    &format!("Range: {}", weapon.range),
                    panel_x + 200.0 - measure_text(
                        &format!("Range: {}", weapon.range),
                        None,
                        18,
                        1.0,
                    ).width / 2.0,
                    panel_y + 175.0,
                    18.0,
                    WHITE,
                );

                draw_text(
                    &format!("Knockback: {}", weapon.knockback),
                    panel_x + 200.0 - measure_text(
                        &format!("Knockback: {}", weapon.knockback),
                        None,
                        18,
                        1.0,
                    ).width / 2.0,
                    panel_y + 200.0,
                    18.0,
                    WHITE,
                );

                // Confirm button
                draw_rectangle(
                    panel_x + 45.0,
                    panel_y + 235.0,
                    140.0,
                    40.0,
                    DARKGREEN,
                );

                draw_text(
                    "CONFIRM",
                    panel_x + 78.0,
                    panel_y + 261.0,
                    20.0,
                    WHITE,
                );

                // Cancel button
                draw_rectangle(
                    panel_x + 215.0,
                    panel_y + 235.0,
                    140.0,
                    40.0,
                    MAROON,
                );

                draw_text(
                    "CANCEL",
                    panel_x + 255.0,
                    panel_y + 261.0,
                    20.0,
                    WHITE,
                );
            }
        }

        if shop_open && pending_purchase.is_none() {
            let mouse_position = mouse_position();
            
            for (index, weapon) in shop_stock.iter().enumerate() {
                let item_y = screen_height() / 2.0 - 40.0 + index as f32 * 60.0;
                
                let item_rect = Rect::new(
                    screen_width() / 2.0 - 170.0,
                    item_y - 25.0,
                    350.0,
                    35.0,
                );

                if is_mouse_button_pressed(MouseButton::Left)
                    && item_rect.contains(vec2(mouse_position.0, mouse_position.1))
                {
                    pending_purchase = Some(index);
                }  
            }
        }

        if let Some(index) = pending_purchase {
            let panel_x = screen_width() / 2.0 - 200.0;
            let panel_y = screen_height() / 2.0 - 150.0;
            
            let confirm_button = Rect::new(
                panel_x + 45.0,
                panel_y + 235.0,
                140.0,
                40.0,
            );

            let cancel_button = Rect::new(
                panel_x + 215.0,
                panel_y + 235.0,
                140.0,
                40.0,
            );

            let mouse_pos = mouse_position();
            let mouse_point = vec2(mouse_pos.0, mouse_pos.1);

            if is_mouse_button_pressed(MouseButton::Left) {
                if confirm_button.contains(mouse_point) {
                    if let Some(weapon) = shop_stock.get(index) {
                        if inventory.weapons.iter().any(|owned| owned.item.name == weapon.item.name) {
                            shop_message = "Already owned!".to_string();
                        } else if inventory.purchase(weapon.clone()) {
                            shop_message = format!("Purchased {}!", weapon.item.name);
                        } else {
                            shop_message = "Not enough gold!".to_string();
                        }

                        shop_message_timer = 2.0;
                    }

                    pending_purchase = None;
                } else if cancel_button.contains(mouse_point) {
                    pending_purchase = None;
                }
            }

            if is_key_pressed(KeyCode::Enter) {
                if let Some(weapon) = shop_stock.get(index) {
                    if inventory.weapons.iter().any(|owned| owned.item.name == weapon.item.name) {
                        shop_message = "Already owned!".to_string();
                    } else if inventory.purchase(weapon.clone()) {
                        shop_message = format!("Purchased {}!", weapon.item.name);
                    } else {
                        shop_message = "Not enough gold!".to_string();
                    }

                    shop_message_timer = 2.0;
                }

                pending_purchase = None;
            }

            if is_key_pressed(KeyCode::Escape) {
                pending_purchase = None;
            }
        }

        if !shop_open {
            if is_key_pressed(KeyCode::Key1) {
                if let Some(weapon) = inventory.weapons.get(0) {
                    equipped_weapon = weapon.clone();
                }
            }
            if is_key_pressed(KeyCode::Key2) {
            if let Some(weapon) = inventory.weapons.get(1) {
                equipped_weapon = weapon.clone();
            }
        }

        if is_key_pressed(KeyCode::Key3) {
            if let Some(weapon) = inventory.weapons.get(2) {
                equipped_weapon = weapon.clone();
            }
        }
    }
        
        

        if shop_message_timer > 0.0 {
                draw_text(
                    &shop_message,
                    screen_width() / 2.0 - 120.0,
                    screen_height() / 2.0 + 180.0,
                    22.0,
                    YELLOW,
                );
            }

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

        if is_key_pressed(KeyCode::E) && !game_over {
                let current_room = dungeon_data.get_room(dungeon_data.current_room_id).unwrap();

                if current_room.room_type == RoomType::Shop {
                    shop_open = !shop_open;
                }
            }    

        if is_key_pressed(KeyCode::I) && !game_over {
            if !shop_open {
                inventory_open = !inventory_open;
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


