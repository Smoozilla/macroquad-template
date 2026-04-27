
use macroquad::prelude::*;

use crate::game::data::sounds::Sounds;

pub mod sounds;

pub struct Data {
    pub ready:bool,
    pub ferris:Texture2D,
    pub sounds:Sounds,
}

impl Data {
    pub fn new() -> Self {
        Self {
            ready:false,
            ferris:Texture2D::from_file_with_format(include_bytes!("../../../assets/ferris.png"), None),
            sounds:Sounds::new()
        }
    }
    pub async fn load_next(&mut self) {
        if !self.sounds.ready {
            self.sounds.load_next().await;
            self.ready = self.sounds.ready;
        }
    }
}