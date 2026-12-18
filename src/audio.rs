use rune::Player;
use std::collections::HashMap;

/// BGM tracks (looped). Players are created lazily on first use so startup
/// does not allocate a media element (and a metadata fetch) per track.
pub const BGM_TRACKS: &[(&str, &str)] = &[
    ("title", "title.mp3"),
    ("stage_tea_garden", "stage_tea_garden.mp3"),
    ("stage_card_clockwork", "stage_card_clockwork.mp3"),
    ("stage_mirror_library", "stage_mirror_library.mp3"),
    ("stage_queen_palace", "stage_queen_palace.mp3"),
    ("stage_wonderland_abyss", "stage_wonderland_abyss.mp3"),
    ("boss_luna", "boss_luna.mp3"),
    ("boss_chronoa", "boss_chronoa.mp3"),
    ("boss_chatnoir", "boss_chatnoir.mp3"),
    ("boss_rouge", "boss_rouge.mp3"),
    ("boss_alice_zero", "boss_alice_zero.mp3"),
];

/// One-shot SE: (name, file, volume, voices).
/// To use higher-quality SE, drop replacement samples (mp3/wav/ogg) into
/// assets/audio/ and point the file name here. No code path synthesizes
/// SE with Web Audio oscillators.
const SFX_TRACKS: &[(&str, &str, f32, usize)] = &[
    ("sfx_shot", "sfx_shot.wav", 0.50, 6),
    ("sfx_hit", "sfx_hit.wav", 0.65, 4),
    ("sfx_item", "sfx_item.wav", 0.55, 2),
    ("sfx_heal", "sfx_heal.wav", 0.55, 2),
    ("sfx_select", "sfx_select.wav", 0.50, 2),
    ("spell_trump", "spell_trump.mp3", 0.45, 1),
];

const BGM_VOLUME: f32 = 0.7;

/// Ticks (~10 s at 60 fps) during which a just-paused BGM keeps being
/// re-paused from `tick()`. Rune's web backend skips the DOM `pause()`
/// call while a `play()` is still pending (the element still reports
/// `paused == true` until enough data arrives), so that pending play
/// would start the previous BGM *under* the new one - the
/// multiple-BGM bug. Re-pausing covers the pending window.
const STALE_PAUSE_TICKS: u32 = 600;

pub struct AudioManager {
    bgm: HashMap<&'static str, Player>,
    sfx: HashMap<&'static str, Vec<Player>>,
    sfx_cursor: HashMap<&'static str, usize>,
    current_bgm: Option<&'static str>,
    suspended: bool,
    stale: Vec<(&'static str, Player)>,
    stale_ticks: u32,
}

impl Default for AudioManager {
    fn default() -> Self {
        Self {
            bgm: HashMap::new(),
            sfx: HashMap::new(),
            sfx_cursor: HashMap::new(),
            current_bgm: None,
            suspended: false,
            stale: Vec::new(),
            stale_ticks: 0,
        }
    }
}

impl AudioManager {
    fn bgm_file(name: &str) -> Option<&'static str> {
        BGM_TRACKS.iter().find(|t| t.0 == name).map(|t| t.1)
    }

    fn bgm_player(&mut self, name: &'static str) -> Option<&Player> {
        if !self.bgm.contains_key(name) {
            let file = Self::bgm_file(name)?;
            let player = Player::audio(media_path(file));
            player.set_volume(BGM_VOLUME);
            player.preload();
            self.bgm.insert(name, player);
        }
        self.bgm.get(name)
    }

    fn mark_stale(&mut self, name: &'static str, player: Player) {
        if let Some(slot) = self.stale.iter_mut().find(|(n, _)| *n == name) {
            slot.1 = player;
        } else {
            self.stale.push((name, player));
        }
        self.stale_ticks = STALE_PAUSE_TICKS;
    }

    fn unmark_stale(&mut self, name: &str) {
        self.stale.retain(|(n, _)| *n != name);
    }

    /// Pause every created BGM except `keep`, remembering them so `tick()`
    /// keeps re-pausing until the browser has dropped any pending play.
    fn pause_other_bgm(&mut self, keep: Option<&'static str>) {
        let others: Vec<(&'static str, Player)> = self
            .bgm
            .iter()
            .filter(|(n, _)| Some(**n) != keep)
            .map(|(n, p)| (*n, p.clone()))
            .collect();
        for (name, player) in others {
            player.pause();
            self.mark_stale(name, player);
        }
    }

    /// Called every poll from `GameState::poll`. Re-pauses recently stopped
    /// BGM players while their `play()` may still be pending in the browser.
    pub fn tick(&mut self) {
        if self.stale_ticks == 0 {
            return;
        }
        self.stale_ticks = self.stale_ticks.saturating_sub(1);
        let stale: Vec<Player> = self.stale.iter().map(|(_, p)| p.clone()).collect();
        for player in &stale {
            player.pause();
        }
        if self.stale_ticks == 0 {
            self.stale.clear();
        }
    }

    pub fn play_bgm(&mut self, name: &'static str) {
        if self.current_bgm == Some(name) && !self.suspended {
            return;
        }
        if Self::bgm_file(name).is_none() {
            self.pause_other_bgm(None);
            self.current_bgm = None;
            self.suspended = false;
            return;
        }
        self.pause_other_bgm(Some(name));
        self.unmark_stale(name);
        if let Some(player) = self.bgm_player(name) {
            player.set_looping(true);
            player.play();
        }
        self.current_bgm = Some(name);
        self.suspended = false;
    }

    pub fn stop_bgm(&mut self) {
        self.pause_other_bgm(None);
        self.current_bgm = None;
        self.suspended = false;
    }

    pub fn pause_all(&mut self) {
        if let Some(name) = self.current_bgm {
            if let Some(player) = self.bgm.get(name) {
                player.pause();
                let player = player.clone();
                self.mark_stale(name, player);
                self.suspended = true;
            }
        }
        for voices in self.sfx.values() {
            for player in voices {
                player.pause();
            }
        }
    }

    pub fn resume_current(&mut self) {
        if !self.suspended {
            return;
        }
        self.suspended = false;
        if let Some(name) = self.current_bgm {
            self.pause_other_bgm(Some(name));
            self.unmark_stale(name);
            if let Some(player) = self.bgm.get(name) {
                player.play();
            }
        }
    }

    pub fn play_sfx(&mut self, name: &'static str) {
        let Some(track) = SFX_TRACKS.iter().find(|t| t.0 == name) else {
            return;
        };
        let (_, file, volume, voices) = *track;
        let pool = self.sfx.entry(name).or_insert_with(|| {
            (0..voices)
                .map(|_| {
                    let player = Player::audio(media_path(file));
                    player.set_volume(volume);
                    player
                })
                .collect()
        });
        if voices == 1 {
            // Long one-shot sting: restart from the top on retrigger.
            pool[0].seek(0.0);
            pool[0].play();
            return;
        }
        let cursor = self.sfx_cursor.entry(name).or_insert(0);
        let start = *cursor;
        let mut chosen = start;
        for offset in 0..voices {
            let idx = (start + offset) % voices;
            if !pool[idx].is_playing() {
                chosen = idx;
                break;
            }
        }
        *cursor = (chosen + 1) % voices;
        pool[chosen].play();
    }
}

fn media_path(file: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        format!("assets/audio/{file}")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        format!("{}/assets/audio/{file}", env!("CARGO_MANIFEST_DIR"))
    }
}
