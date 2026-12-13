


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

#[derive(Clone)]
enum ObstacleType {
    Pillar,
    Barrier,
    Pit,
}

#[derive(Clone)]
struct Obstacle {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    obstacle_type: ObstacleType,
}