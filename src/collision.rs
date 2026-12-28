


pub fn is_solid_tile(
        dungeon: &[Vec<i32>],
        tile_x: usize,
        tile_y: usize,
    ) -> bool {
        let tile = dungeon[tile_y][tile_x];
        matches!(tile, 2 | 3 | 4)
    }

    pub fn is_pit_tile(
        dungeon: &[Vec<i32>],
        tile_x: usize,
        tile_y: usize,
    ) -> bool {
        dungeon[tile_y][tile_x] == 5
    }

    pub fn check_pit_collision(
        dungeon: &[Vec<i32>],
        player_x: f32,
        player_y: f32,
        tile_size: f32,
    ) -> bool {

        let dungeon_height = dungeon.len();
        let dungeon_width = dungeon[0].len();
        let foot_y = player_y + 120.0;

        let start_x = (player_x / tile_size) as usize;
        let end_x = ((player_x + 127.0) / tile_size) as usize;

        let tile_y = (foot_y / tile_size) as usize;

        for tile_x in start_x..=end_x {

            if tile_y < dungeon_height 
                && tile_x < dungeon_width
                && is_pit_tile(dungeon, tile_x, tile_y)
            {
                return true;
            }
        }
        false
    }

    pub fn check_collision(
        dungeon: &[Vec<i32>],
        player_x: f32,
        player_y: f32,
        player_size: f32,
        tile_size: f32,
    ) -> bool {
        let dungeon_height = dungeon.len();
        let dungeon_width = dungeon[0].len();
        
        let corners = [
            (player_x, player_y),
            (player_x + player_size, player_y),
            (player_x, player_y + player_size),
            (player_x +player_size, player_y + player_size),
        ];

        for (x, y) in corners {
            let tile_x = (x / tile_size) as usize;
            let tile_y = (y / tile_size) as usize;

            if tile_y >= dungeon_height || tile_x >= dungeon_width {
                return true;
            }

            if is_solid_tile(dungeon, tile_x, tile_y) {
                return true;
            }
        }

        false
    }