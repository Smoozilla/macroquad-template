use macroquad::prelude::*;

use crate::game::Game;

pub mod game;

#[macroquad::main("Example Game")]
async fn main() {
    let mut game = Game::new();
    loop {
        clear_background(Color::from_rgba(217, 197, 170, 255));
        if !game.state.data.ready {
            game.state.data.load_next().await;
        } else {
            game.update();
            next_frame().await
        }
    }
}