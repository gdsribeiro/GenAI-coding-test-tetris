use macroquad::prelude::*;

mod types;
mod pieces;
mod game;

use game::GameState;

#[macroquad::main("Tetris")]
async fn main() {
    let mut game_state = GameState::new();
    game_state.spawn_piece();
    
    loop {
        let dt = get_frame_time();
        
        game_state.handle_input(dt);
        game_state.update(dt);
        game_state.draw();
        
        next_frame().await;
    }
}