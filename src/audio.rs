#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundTrigger {
    Move,
    Select,
    InvalidMove,
    Win,
    Loss,
    ButtonClick,
    Train,
    RoverForward,
    RoverReverse,
    Story,
    StopStory,
}

#[cfg(target_arch = "wasm32")]
mod wasm_backend {
    use super::SoundTrigger;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn play_sound_move();
        fn play_sound_select();
        fn play_sound_invalid();
        fn play_sound_win();
        fn play_sound_loss();
        fn play_sound_click();
        fn play_sound_train();
        fn play_sound_rover_forward();
        fn play_sound_rover_reverse();
        fn play_sound_story();
        fn stop_sound_story();
    }

    pub struct SoundBackend;

    impl SoundBackend {
        pub async fn new() -> Self {
            Self
        }

        pub fn play(&self, trigger: SoundTrigger) {
            unsafe {
                match trigger {
                    SoundTrigger::Move => play_sound_move(),
                    SoundTrigger::Select => play_sound_select(),
                    SoundTrigger::InvalidMove => play_sound_invalid(),
                    SoundTrigger::Win => play_sound_win(),
                    SoundTrigger::Loss => play_sound_loss(),
                    SoundTrigger::ButtonClick => play_sound_click(),
                    SoundTrigger::Train => play_sound_train(),
                    SoundTrigger::RoverForward => play_sound_rover_forward(),
                    SoundTrigger::RoverReverse => play_sound_rover_reverse(),
                    SoundTrigger::Story => play_sound_story(),
                    SoundTrigger::StopStory => stop_sound_story(),
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_backend {
    use super::SoundTrigger;
    use macroquad::audio::{load_sound, play_sound_once, stop_sound, Sound};

    async fn load_optional_sound(filename: &str) -> Option<Sound> {
        match load_sound(filename).await {
            Ok(sound) => Some(sound),
            Err(err) => {
                eprintln!("Failed to load sound '{filename}': {err:?}");
                None
            }
        }
    }

    pub struct SoundBackend {
        snd_move: Option<Sound>,
        snd_select: Option<Sound>,
        snd_invalid: Option<Sound>,
        snd_win: Option<Sound>,
        snd_loss: Option<Sound>,
        snd_click: Option<Sound>,
        snd_train: Option<Sound>,
        snd_rover_forward: Option<Sound>,
        snd_rover_reverse: Option<Sound>,
        snd_story: Option<Sound>,
    }

    impl SoundBackend {
        pub async fn new() -> Self {
            Self {
                snd_move: load_optional_sound("move.wav").await,
                snd_select: load_optional_sound("select.wav").await,
                snd_invalid: load_optional_sound("invalid.wav").await,
                snd_win: load_optional_sound("win.wav").await,
                snd_loss: load_optional_sound("loss.wav").await,
                snd_click: load_optional_sound("click.wav").await,
                snd_train: load_optional_sound("train.wav").await,
                snd_rover_forward: load_optional_sound("rover_forward.wav").await,
                snd_rover_reverse: load_optional_sound("rover_reverse.wav").await,
                snd_story: load_optional_sound("fox_and_hounds_story.ogg").await,
            }
        }

        pub fn play(&self, trigger: SoundTrigger) {
            match trigger {
                SoundTrigger::Story => {
                    if let Some(snd) = &self.snd_story {
                        play_sound_once(snd);
                    }
                }
                SoundTrigger::StopStory => {
                    if let Some(snd) = &self.snd_story {
                        stop_sound(snd);
                    }
                }
                _ => {
                    let sound = match trigger {
                        SoundTrigger::Move => &self.snd_move,
                        SoundTrigger::Select => &self.snd_select,
                        SoundTrigger::InvalidMove => &self.snd_invalid,
                        SoundTrigger::Win => &self.snd_win,
                        SoundTrigger::Loss => &self.snd_loss,
                        SoundTrigger::ButtonClick => &self.snd_click,
                        SoundTrigger::Train => &self.snd_train,
                        SoundTrigger::RoverForward => &self.snd_rover_forward,
                        SoundTrigger::RoverReverse => &self.snd_rover_reverse,
                        SoundTrigger::Story | SoundTrigger::StopStory => unreachable!(),
                    };

                    if let Some(snd) = sound {
                        play_sound_once(snd);
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_backend::SoundBackend;

#[cfg(not(target_arch = "wasm32"))]
pub use native_backend::SoundBackend;

pub struct SoundManager {
    backend: SoundBackend,
    muted: bool,
}

impl SoundManager {
    pub async fn new() -> Self {
        Self {
            backend: SoundBackend::new().await,
            muted: false,
        }
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn play(&self, trigger: SoundTrigger) {
        if !self.muted {
            self.backend.play(trigger);
        }
    }

    pub fn stop_story(&self) {
        self.backend.play(SoundTrigger::StopStory);
    }
}
