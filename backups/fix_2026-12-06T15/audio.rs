use rune::Player;

pub const TRACKS: &[(&str, &str)] = &[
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
    ("spell_trump", "spell_trump.mp3"),
    ("sfx_heal", "sfx_heal.mp3"),
    ("sfx_hit", "sfx_item.mp3"),
    ("sfx_item", "sfx_item.mp3"),
    ("sfx_select", "sfx_select.mp3"),
    ("sfx_shot", "sfx_shot.mp3"),
];

pub struct AudioManager {
    players: Vec<(&'static str, Player)>,
    current_bgm: Option<&'static str>,
}

impl Default for AudioManager {
    fn default() -> Self {
        let players = TRACKS
            .iter()
            .map(|(name, file)| (*name, Player::audio(media_path(file))))
            .collect();
        Self {
            players,
            current_bgm: None,
        }
    }
}

impl AudioManager {
    pub fn play_bgm(&mut self, name: &'static str) {
        if self.current_bgm == Some(name) {
            return;
        }
        if let Some((_, player)) = self.players.iter().find(|(track, _)| *track == name) {
            player.set_looping(true);
            player.play();
            self.current_bgm = Some(name);
        }
    }

    pub fn stop_bgm(&mut self) {
        if let Some((_, player)) = self
            .players
            .iter()
            .find(|(track, _)| Some(*track) == self.current_bgm)
        {
            player.pause();
        }
        self.current_bgm = None;
    }

    pub fn pause_all(&self) {
        for (_, player) in &self.players {
            player.pause();
        }
    }

    pub fn resume_current(&self) {
        if let Some((_, player)) = self
            .players
            .iter()
            .find(|(track, _)| Some(*track) == self.current_bgm)
        {
            player.play();
        }
    }

    pub fn play_sfx(&self, name: &str) {
        if let Some((_, player)) = self.players.iter().find(|(track, _)| *track == name) {
            player.set_looping(false);
            player.play();
        }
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
