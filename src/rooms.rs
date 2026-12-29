use macroquad::prelude::*;

#[derive(Clone)]
    pub enum RoomShape {
    Rectangle,
    Square,
    Circular,
    Irregular,
}

#[derive(Clone, PartialEq)]
pub enum DoorDirection {
    North,
    South,
    East,
    West,
}

#[derive(Clone, PartialEq)]
pub enum RoomType {
    Combat,
    Treasure,
    Rest,
    Boss,
    Shop,
}

#[derive(Clone)]
pub struct Door {
    pub direction: DoorDirection,
    pub room_type: RoomType,
}

#[derive(Clone)]
pub struct DoorPosition {
    pub x: usize,
    pub y: usize,
    pub room_type: RoomType,
    pub direction: DoorDirection,
}

#[derive(Clone)]
pub struct RoomTemplate {
    pub width: usize,
    pub height: usize,
    pub shape: RoomShape,
    pub doors: Vec<Door>,
    pub obstacles: Vec<Obstacle>,
    pub spawn_points: Vec<SpawnPoint>,
    pub waves: Vec<EnemyWave>,
}

#[derive(Clone)]
pub enum ObstacleType {
    Pillar,
    Barrier,
    Pit,
}

#[derive(Clone)]
pub struct Obstacle {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub obstacle_type: ObstacleType,
}

#[derive(Clone)]
pub enum EnemyType {
    Goblin,
    Orc,
    Skeleton,
    Kobold,
    Wolf,
    Gremlin,
    Zombie,
}

#[derive(Clone)]
pub struct WaveSpawn {
    pub enemy_type: EnemyType,
    pub amount: usize,
    pub spawn_points: Vec<usize>,
}

#[derive(Clone)]
pub struct EnemyWave {
    pub spawns: Vec<WaveSpawn>,
}

#[derive(Clone)]
pub struct SpawnPoint {
    pub x: usize,
    pub y: usize,
}

pub fn generate_room(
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
                        direction: DoorDirection::North,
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
                        direction: DoorDirection::South,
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
                        direction: DoorDirection::East,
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
                        direction: DoorDirection::West,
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

pub fn generate_obstacles(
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
                };
            }
        }
    }
}

pub fn select_room(
    room_type: &RoomType,
    combat_rooms: &[RoomTemplate],
    shop_rooms: &[RoomTemplate],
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
        RoomType::Shop => {
            let index = rand::gen_range(0, shop_rooms.len());

            shop_rooms[index].clone()
        }
        RoomType::Boss => {
            let index = rand::gen_range(0, combat_rooms.len());

            combat_rooms[index].clone()
        }
    }
}

pub fn get_room_color(room_type: &RoomType) -> Color {
    match room_type {
        RoomType::Combat => RED,
        RoomType::Treasure => GOLD,
        RoomType::Rest => GREEN,
        RoomType::Boss => BLUE,
        RoomType::Shop => PURPLE,
    }
}