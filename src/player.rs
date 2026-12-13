        use macroquad::prelude::*;
        use crate::collision;

        pub fn move_player(
            player_x: &mut f32,
            player_y: &mut f32,
            player_speed: f32,
            player_facing_left: &mut bool,
            dungeon: &Vec<Vec<i32>>,
            tile_size: f32,
            knockback_timer: &mut f32,
            knockback_velocity: Vec2,
        ) {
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
            *player_facing_left = true;
        }

        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_x += 1.0;
            *player_facing_left = false;
        }

        let movement = vec2(move_x, move_y).normalize_or_zero() * player_speed * get_frame_time();

        let next_x = *player_x + movement.x;

        if !collision::check_collision(dungeon, next_x, *player_y, 128.0, tile_size) {
            *player_x = next_x;
        }
    

        let next_y = *player_y + movement.y;

        if !collision::check_collision(dungeon, *player_x, next_y, 128.0, tile_size) {
            *player_y = next_y;
        }

        if *knockback_timer > 0.0 {
            *knockback_timer -= get_frame_time();

            let knockback_movement = knockback_velocity * get_frame_time();

            let next_x = *player_x + knockback_movement.x;

            if !collision::check_collision(dungeon, next_x, *player_y, 128.0, tile_size) {
                *player_x = next_x;
            }

            let next_y = *player_y + knockback_movement.y;

            if !collision::check_collision(dungeon, *player_x, next_y, 128.0, tile_size) {
                *player_y = next_y;
            }
        }
        }  