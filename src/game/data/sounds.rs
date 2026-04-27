use std::collections::HashMap;

use macroquad::audio::{Sound, load_sound_from_bytes};



#[derive(Hash, Eq, PartialEq)]
pub enum SoundID {
    Pickup,
    Damage,
}

impl SoundID {
    pub fn default_volume(&self) -> f32 {
        match self {
            SoundID::Pickup => 0.5,
            _=> 1.0,
        }
    }
}

pub struct Sounds {
    pub ready:bool,
    sounds:HashMap<SoundID, Sound>,
    to_load:Vec<SoundID>,
}

impl Sounds {
    pub fn new() -> Self {
        Self {
            ready:false,
            sounds:HashMap::new(),
            to_load:vec![SoundID::Pickup, SoundID::Damage],
        }
    }
    pub async fn load_next(&mut self) {
        if let Some(soundid) = self.to_load.pop() {
            if let Ok(sound) = load_sound_from_bytes(load_embedded_sound(&soundid)).await {
                self.sounds.insert(soundid, sound);
            }
        } else { self.ready = true; }
    }
    pub fn get(&self, soundid:&SoundID) -> Option<&Sound> {
        self.sounds.get(soundid)
    }

}

pub fn load_embedded_sound(soundid:&SoundID) -> &'static [u8] {
    match soundid {
        SoundID::Pickup => include_bytes!("../../../assets/sounds/powerUp.wav"),
        SoundID::Damage => include_bytes!("../../../assets/sounds/hitHurt.wav"),
        _ => panic!("Unknown SoundID!"),
    }
}