
use macroquad::prelude::*;

use crate::game::state::State;


#[derive(Default)]
pub struct Input {
    move_buffer:Vec2
}

impl Input {
    pub fn update(&mut self, state:&mut State) {
        self.move_buffer.y = if is_key_down(KeyCode::S) { 1. } else if is_key_down(KeyCode::W) { -1. } else { 0. };
        self.move_buffer.x = if is_key_down(KeyCode::D) { 1. } else if is_key_down(KeyCode::A) { -1. } else { 0. };
        state.input.move_dir = if self.move_buffer.x == 0. && self.move_buffer.y == 0. { None } else { Some(self.move_buffer) };

        if get_last_key_pressed() == Some(KeyCode::Escape) {
            if state.gameover {
                state.reset = true;
                return;
            }
            state.paused = !state.paused;
        }
    }
}