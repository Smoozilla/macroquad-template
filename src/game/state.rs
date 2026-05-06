use macroquad::{audio::{PlaySoundParams, play_sound}, prelude::*};

use crate::game::data::{Data, sounds::SoundID};

pub struct Settings {
    pub volume:f32
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume:1.0,
        }
    }
}

impl Settings {
    pub fn new() -> Self {
        //if load from backup
        //else
        Default::default()
    }
}

#[derive(Default)]
pub struct InputState {
    pub move_dir:Option<Vec2>,
}

pub struct State {
    pub data:Data,
    pub settings:Settings,
    pub delta:f32,
    //time incremented always, including paused
    pub time:f32,
    //time incremented when not paused
    pub game_time:f32,
    // render alpha to keep drawing smooth between frames
    pub ralpha:f32,
    pub paused:bool,
    pub gameover:bool,
    pub reset:bool,
    pub points:usize,
    pub input:InputState,
}

impl State {
    pub fn new() -> Self {
        Self {
            data:Data::new(), //this can be expanded to load one per frame, checking for ready, etc.
            settings:Settings::new(),
            delta:0.,
            time:0.,
            game_time:0.,
            ralpha:0.,
            paused:false,
            gameover:false,
            reset:false,
            points:0,
            input:InputState::default()
        }
    }
    pub fn reset(&mut self) {
        // reset state values without reloading textures
        self.paused = false;
        self.gameover = false;
        self.reset = false;
        self.points = 0;
        self.delta = 0.;
        self.time = 0.;
        self.game_time = 0.;
        self.ralpha = 0.;
        self.input = InputState::default();
    }
    pub fn update(&mut self) {
        self.delta = get_frame_time();
        self.time += self.delta;
        if !self.paused { self.game_time += self.delta; }
    }
    pub fn play_sound(&self, soundid: SoundID) {
            if let Some(sound) = self.data.sounds.get(&soundid) {
                let params = PlaySoundParams {
                    volume: self.settings.volume * soundid.default_volume(),
                    ..PlaySoundParams::default()
                };
                play_sound(sound, params);
            }
    }
}
