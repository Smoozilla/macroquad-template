use macroquad::prelude::*;

use crate::game::{engine::Engine, input::Input, state::State};

pub mod data;
pub mod ui;
pub mod engine;
pub mod input;
pub mod mobile;
pub mod pickup;
pub mod state;

static FIXED_DELTA_TIME:f32 = 1.0 / 30.0;

pub struct Game {
    pub state:State,
    pub input:Input,
    pub engine:Engine,
    pub accumulator:f32,
}

impl Game {
    pub fn new() -> Self {
        let mut state = State::new();
        Self {
            engine:Engine::new(&mut state),
            input:Input::default(),
            state,
            accumulator:0.,
        }
    }
    pub fn update(&mut self) {
        if self.state.reset {
            self.state.reset();
            self.engine = Engine::new(&mut self.state);
        }
        self.state.update();
        self.input.update(&mut self.state);
        
        // when paused, update does nothing, but draw still draws
        if !self.state.paused && !self.state.gameover {
            self.accumulator += self.state.delta;

            //afix the update
            self.state.delta = FIXED_DELTA_TIME;
            while self.accumulator >= self.state.delta {
                self.engine.update(&mut self.state);
                self.accumulator -= self.state.delta;
            }
            
            self.state.ralpha = self.accumulator / self.state.delta;
        }

        self.engine.draw(&self.state);
    }
}