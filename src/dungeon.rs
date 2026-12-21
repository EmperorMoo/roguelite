use crate::rooms::{DoorDirection, DoorPosition, RoomShape, RoomType, Obstacle, RoomTemplate};
use crate::enemies::Enemy;
use crate::loot::LootDrop;
#[derive(Clone)]
pub struct RoomData {
    pub id: usize,

    //Room location and dimensions
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub room_type: RoomType,

    // Room generation
    pub template: RoomTemplate,

    // Room progress
    pub visited: bool,
    pub encounter_complete: bool,
    pub current_wave: usize,
    pub wave_started: bool,
    pub enemies: Vec<Enemy>,
    pub loot_drops: Vec<LootDrop>,
}

#[derive(Clone)]
pub struct RoomConnection {
    pub from_room: usize,
    pub to_room: usize,
    pub direction: DoorDirection,
}

pub struct Dungeon {
    pub rooms: Vec<RoomData>,
    pub connections: Vec<RoomConnection>,
    pub current_room_id: usize,
    pub next_room_id: usize,
}

impl Dungeon {
    pub fn new() -> Self {
        Self {
            rooms: Vec::new(),
            connections: Vec::new(),
            current_room_id: 0,
            next_room_id: 1,
        }
    }

    pub fn add_room(&mut self, mut room: RoomData) -> usize {
        room.id = self.next_room_id;

        let room_id = room.id;

        self.rooms.push(room);
        self.next_room_id += 1;

        room_id
    }

    pub fn create_room(
        &mut self,
        room_type: RoomType,
        template: RoomTemplate,
        x: usize,
        y: usize,
    ) -> usize {
        let room = RoomData {
            id: 0,
            x,
            y,
            width: template.width,
            height: template.height,
            room_type,
            template,
            visited: false,
            encounter_complete: false,
            current_wave: 0,
            wave_started: false,
            enemies: Vec::new(),
            loot_drops: Vec::new(),
        };

        self.add_room(room)
    }

    pub fn set_starting_room(
        &mut self,
        room_type: RoomType,
        template: RoomTemplate,
        x: usize,
        y: usize,
    ) {
        let room = RoomData {
            id: 0,
            x,
            y,
            width: template.width,
            height: template.height,
            room_type,
            template,
            visited: true,
            encounter_complete: false,
            current_wave: 0,
            wave_started: false,
            enemies: Vec::new(),
            loot_drops: Vec::new(),
        };

        self.rooms.push(room);
        self.current_room_id = 0;
    }

    //pub fn set_starting_room(&mut self, mut room: RoomData) {
        //room.id = 0;
        //room.visited = true;

        //self.rooms.push(room);
        //self.current_room_id = 0;
    //}
        //room.visited = true;

        //self.rooms.push(room);
        //self.current_room_id = 0;
    //}
    //}
    //}    pub fn add_room(&mut self, mut room: RoomData) -> usize {
        //room.id = self.next_room_id;

        //let room_id = room.id;

        //self.rooms.push(room);
        //self.next_room_id += 1;

        //room_id
    //}
        //let room_id = room.id;

        //self.rooms.push(room);
        //self.next_room_id += 1;

        //room_id
    //}
        //self.next_room_id += 1;

        //room_id
    //}

    pub fn connect_rooms(
        &mut self,
        from_room: usize,
        to_room: usize,
        direction: DoorDirection,
    ) {
        let opposite_direction = match direction {
            DoorDirection::North => DoorDirection::South,
            DoorDirection::South => DoorDirection::North,
            DoorDirection::East => DoorDirection::West,
            DoorDirection::West => DoorDirection::East,
        };

        self.connections.push(RoomConnection {
            from_room,
            to_room,
            direction: direction.clone(),
        });

        self.connections.push(RoomConnection {
            from_room: to_room,
            to_room: from_room,
            direction: opposite_direction,
        });
    }

    pub fn get_connected_room(
        &self,
        from_room: usize,
        direction: &DoorDirection,
    ) -> Option<usize> {
        self.connections
        .iter()
        .find(|connection| {
            connection.from_room == from_room && connection.direction == *direction
        })
        .map(|connection| connection.to_room)
    }

    pub fn get_room(&self, room_id: usize) -> Option<&RoomData> {
        self.rooms.iter().find(|room| room.id == room_id)
    }

    pub fn get_room_mut(&mut self, room_id: usize) -> Option<&mut RoomData> {
        self.rooms.iter_mut().find(|room| room.id == room_id)
    }

    pub fn has_room(&self, room_id: usize) -> bool {
        self.rooms.iter().any(|room| room.id == room_id)
    }

    pub fn enter_room(&mut self, room_id: usize) -> bool {
        if let Some(room) = self.rooms.iter_mut().find(|room| room.id == room_id) {
            room.visited = true;
            self.current_room_id = room_id;
            true
        } else {
            false
        }
    }

    pub fn complete_encounter(&mut self, room_id: usize) {
        if let Some(room) = self.get_room_mut(room_id) {
            room.encounter_complete = true;
        }
    }
}
