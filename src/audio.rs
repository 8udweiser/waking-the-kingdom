use rune::Player;
use std::collections::HashMap;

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

// 同一SEを同時に鳴らす最大ボイス数（連射・被弾・敵撃破等でSEが途切れないよう）
const SFX_VOICES: usize = 4;

pub struct AudioManager {
    bgm: Vec<(&'static str, Player)>,
    sfx: HashMap<&'static str, Vec<Player>>,
    sfx_cursor: HashMap<&'static str, usize>,
    current_bgm: Option<&'static str>,
}

impl Default for AudioManager {
    fn default() -> Self {
        let bgm = TRACKS
            .iter()
            .map(|(name, file)| {
                let player = Player::audio(media_path(file));
                player.set_volume(0.7);
                (*name, player)
            })
            .collect();
        let mut sfx = HashMap::new();
        let mut sfx_cursor = HashMap::new();
        for (name, file) in TRACKS {
            let volume = if *name == "spell_trump" { 0.4 } else { 0.55 };
            let voices: Vec<Player> = (0..SFX_VOICES)
                .map(|_| {
                    let player = Player::audio(media_path(file));
                    player.set_volume(volume);
                    player
                })
                .collect();
            sfx.insert(*name, voices);
            sfx_cursor.insert(*name, 0);
        }
        Self {
            bgm,
            sfx,
            sfx_cursor,
            current_bgm: None,
        }
    }
}

impl AudioManager {
    pub fn play_bgm(&mut self, name: &'static str) {
        // 同じBGMが既に再生中ならブツ切れ防止のため何もしない
        if self.current_bgm == Some(name) {
            return;
        }
        // current_bgm の管理がズレていても重ならないよう、全BGMを止めてから対象を鳴らす
        for (_, player) in &self.bgm {
            player.pause();
        }
        if let Some((_, player)) = self.bgm.iter().find(|(track, _)| *track == name) {
            player.set_looping(true);
            player.play();
            self.current_bgm = Some(name);
        } else {
            self.current_bgm = None;
        }
    }

    pub fn stop_bgm(&mut self) {
        for (_, player) in &self.bgm {
            player.pause();
        }
        self.current_bgm = None;
    }

    pub fn pause_all(&self) {
        for (_, player) in &self.bgm {
            player.pause();
        }
        for voices in self.sfx.values() {
            for player in voices {
                player.pause();
            }
        }
    }

    pub fn resume_current(&self) {
        if let Some((_, player)) = self
            .bgm
            .iter()
            .find(|(track, _)| Some(*track) == self.current_bgm)
        {
            player.play();
        }
    }

    // ポリフォニー対応：同一SEでもボイスを回しながら重ねて再生する
    pub fn play_sfx(&mut self, name: &'static str) {
        let Some(voices) = self.sfx.get_mut(name) else {
            return;
        };
        let cursor = self.sfx_cursor.entry(name).or_insert(0);
        let voice = &mut voices[*cursor];
        *cursor = (*cursor + 1) % SFX_VOICES;
        voice.play();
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
