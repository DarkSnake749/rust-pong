use ::rand::Rng;
use macroquad::prelude::*;

const PADDLE_SIZE: Vec2 = Vec2::from_array([10.3, 42.0]);
const BALL_SIZE: Vec2 = Vec2::from_array([10.0, 10.0]);

const PADDLE_SPEED: f32 = 5.0;
const BALL_SPEED: f32 = 2.0;

#[macroquad::main("Pong")]
async fn main() {

    // 0. #2c3e50 1. #1abc9c 2. #2ecc71 3. #3498db 4. #e74c3c 5. #9b59b6
    let colors = [
        Color::from_hex(0x2c3e50),
        Color::from_hex(0x1abc9c),
        Color::from_hex(0x2ecc71),
        Color::from_hex(0x3498db),
        Color::from_hex(0xe74c3c),
        Color::from_hex(0x9b59b6),
    ];

    let paddle_offset: Vec2 = Vec2 { 
        x: (85.7), 
        y: (screen_height() * 0.5 - PADDLE_SIZE.y * 0.5) 
    };

    let mut paddle_player = Rect::new(
        paddle_offset.x,
        paddle_offset.y,
        PADDLE_SIZE.x,
        PADDLE_SIZE.y
    );

    let mut paddle_enemy = Rect::new(
        screen_width() - (paddle_offset.x + PADDLE_SIZE.x),
        paddle_offset.y,
        PADDLE_SIZE.x,
        PADDLE_SIZE.y
    );

    let mut ball = Rect::new(
        screen_width() * 0.5,
        screen_height() * 0.5,
        BALL_SIZE.x,
        BALL_SIZE.y
    );
    let mut ball_dir: Vec2 = Vec2 { x: -2.0, y: 0.0 };

    loop {
        clear_background(colors[0]);
        // * Draw static elements
        // TODO
        
        // * Draw non-static elements
        draw_rectangle(
            paddle_player.x, 
            paddle_player.y, 
            paddle_player.w, 
            paddle_player.h, 
            WHITE
        );

        draw_rectangle(
            paddle_enemy.x,
            paddle_enemy.y,
            paddle_enemy.w,
            paddle_enemy.h,
            WHITE
        );

        draw_rectangle(
            ball.x,
            ball.y,
            ball.w,
            ball.h,
            WHITE
        );
        
        // * Update the ball
        let (new_ball_pos, new_dir) = get_new_ball_pos(ball.x, ball.y, ball_dir.x, ball_dir.y);
        let (new_ball_pos, new_dir) = ball_collision (
            new_ball_pos, new_dir, paddle_player.clone(), paddle_enemy.clone());

        ball.x = new_ball_pos.x;
        ball.y = new_ball_pos.y;
        ball_dir = new_dir;

        // * Update the player
        let player_dir = get_player_dir();
        paddle_player.y = cap_paddle_position(paddle_player.y + player_dir * PADDLE_SPEED);

        // * Update the enemy
        paddle_enemy.y = cap_paddle_position(
            ai_movement(paddle_enemy.y, new_ball_pos, ball_dir));

        next_frame().await
    }
}

fn get_new_ball_pos(x: f32, y: f32, dir_x: f32, dir_y: f32) -> (Vec2, Vec2) {
    let mut new_pos = Vec2 {x: x, y: y};
    let mut new_dir = Vec2 {x: dir_x, y: dir_y};

    new_pos.x += dir_x * BALL_SPEED;
    new_pos.y += dir_y * BALL_SPEED;

    // * Cap the position
    if new_pos.y <= 0.0 {
        new_pos.y = 0.0;
        new_dir.y = -new_dir.y;
    }

    if new_pos.y + BALL_SIZE.y >= screen_height() {
        new_pos.y = screen_height() - BALL_SIZE.y;
        new_dir.y = -new_dir.y;
    }

    return (new_pos, new_dir)
}

fn ball_collision(pos: Vec2, dir: Vec2, player_rect: Rect, enemy_rect: Rect) -> (Vec2, Vec2) {
    let mut new_pos = pos;
    let mut new_dir = dir;

    // * Collision with player
    if new_pos.x + BALL_SIZE.x >= player_rect.x
    && new_pos.x <= player_rect.x + player_rect.w
    && new_pos.y + BALL_SIZE.y >= player_rect.y 
    && new_pos.y <= player_rect.y + player_rect.h
    {
        new_pos.x = player_rect.x + player_rect.w;
        new_dir = calculate_ball_new_velocity(dir.x, pos, player_rect.y);
    }

    // * Collision with enemy
    else if new_pos.x + BALL_SIZE.x >= enemy_rect.x
    && new_pos.x <= enemy_rect.x + enemy_rect.w
    && new_pos.y + BALL_SIZE.y >= enemy_rect.y 
    && new_pos.y <= enemy_rect.y + enemy_rect.h {
        new_pos.x = enemy_rect.x - BALL_SIZE.x;
        new_dir = calculate_ball_new_velocity(dir.x, pos, enemy_rect.y);
    }

    return (new_pos, new_dir)
}

fn calculate_ball_new_velocity(dir_x: f32, ball_pos: Vec2, paddle_pos_y: f32) -> Vec2 {
    let section = ((1.0 / (PADDLE_SIZE.y / 8.0)) * (ball_pos.y - paddle_pos_y)) as usize;
    let sign_x = dir_x / dir_x.abs();
    
    if section <= 0 {
        return Vec2::new(0.5 * -sign_x, -1.5);
    }

    if section == 1 {
        return Vec2::new(-sign_x, -1.0);
    }

    if section == 2 {
        return Vec2::new(1.5 * -sign_x, -0.5);
    }

    if section == 3 {
        return Vec2::new(2.0 * -sign_x, 0.0);
    }

    if section == 4 {
        return Vec2::new(2.0 * -sign_x, 0.0);
    }

    if section == 5 {
        return Vec2::new(1.5 * -sign_x, 0.5);
    }

    if section == 6 {
        return Vec2::new(-sign_x, 1.0);
    }

    if section >= 7 {
        return Vec2::new(0.5 * -sign_x, 1.5);
    }

    return Vec2::new(-sign_x, 1.0);
}

fn get_player_dir() -> f32 {
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        return -1.0
    }

    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        return 1.0;
    }

    return 0.0
}

fn ai_movement(pos_y: f32, ball_pos: Vec2, ball_dir: Vec2) -> f32 {
    let speed_factor = get_speed_factor(ball_dir.x);
    let dir = get_enemy_dir(pos_y, ball_pos.y);

    return pos_y + dir * PADDLE_SPEED / speed_factor;
}

fn get_speed_factor(ball_dir_x: f32) -> f32 {
    // ? Going left
    if ball_dir_x < 0.0 { 
        return 4f32;
    }

    // ? Going right
    else {
        return 2.53f32;
    }
}

fn get_enemy_dir(paddle_pos_y: f32, ball_pos_y: f32) -> f32 {
    const SEMI_BALL_SIZE: f32 = BALL_SIZE.y / 2.0;
    
    let pos_idx = ::rand::thread_rng().gen_range(0..=4);
    let possible_trg_pos: Vec<f32> = vec![
        0.0, PADDLE_SIZE.y / 1.5, PADDLE_SIZE.y / 2.0, PADDLE_SIZE.y / 3.0, PADDLE_SIZE.y];
    let choice = possible_trg_pos[pos_idx];

    let paddle_centered_position: f32 = PADDLE_SIZE.y - choice;

    // ? Going down
    if paddle_pos_y + paddle_centered_position < ball_pos_y + SEMI_BALL_SIZE {
        return 1.0;
    } 

    // ? Going up
    else {
        return -1.0;
    }
}

fn cap_paddle_position(current_pos: f32) -> f32 {
    if current_pos < 0.0 {
        return 0.0
    }

    if current_pos + PADDLE_SIZE.y > screen_height() {
        return screen_height() - PADDLE_SIZE.y
    }

    return current_pos
}
