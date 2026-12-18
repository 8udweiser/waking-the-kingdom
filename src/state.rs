use std::time::Duration;

use rune::{Key, KeyEvent, Phase, Tx};

use crate::assets::Assets;
use crate::audio::AudioManager;
use crate::i18n::{TextKey, dialogue_script, orb_name, story_pages, tr};
use crate::model::*;
use crate::save;
use crate::sim::{CollectedItem, Run};

pub struct GameState {
    pub screen: Screen,
    pub assets: Option<Assets>,
    pub audio: AudioManager,
    pub save: SaveData,
    pub run: Option<Run>,
    pub input: InputState,
    pub accumulator: f32,
    pub last_clock: Option<f64>,
    pub story_page: usize,
    pub dialogue_page: usize,
    pub result_cleared: bool,
    pub result_score: u64,
    pub notice: String,
    pub notice_timer: f32,
    pub focus_drag_position: Option<(f32, f32)>,
    pub paused: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            assets: None,
            audio: AudioManager::default(),
            save: save::load(),
            run: None,
            input: InputState::default(),
            accumulator: 0.0,
            last_clock: None,
            story_page: 0,
            dialogue_page: 0,
            result_cleared: false,
            result_score: 0,
            notice: String::new(),
            notice_timer: 0.0,
            focus_drag_position: None,
            paused: false,
        }
    }
}

impl GameState {
    pub fn setup(&mut self, waker: rune::Waker) {
        self.assets = Some(Assets::new(waker));
    }

    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        self.audio.tick();
        let mut changed = false;
        if self
            .assets
            .as_ref()
            .is_some_and(|assets| assets.process_pending_transparency())
        {
            changed = true;
        }
        if self.notice_timer > 0.0 {
            self.notice_timer -= FIXED_STEP;
            if self.notice_timer <= 0.0 {
                self.notice.clear();
                changed = true;
            }
        }

        if self.screen != Screen::Playing || self.paused {
            // avoid stale special request carrying across pause/menu transitions
            self.input.special_requested = false;
            self.input.special_armed = true;
            self.input.special = false;
        }
        if self.screen == Screen::Playing && !self.paused {
            let last = self.last_clock.replace(now).unwrap_or(now);
            let delta = ((now - last).max(0.0) as f32).min(0.25);
            self.accumulator += delta;
            let phase_at_poll_start = self.run.as_ref().map(|run| run.phase);
            let mut auto_advance_dialogue = false;
            let mut steps = 0;
            while self.accumulator >= FIXED_STEP && steps < 8 {
                self.accumulator -= FIXED_STEP;
                steps += 1;
                let old_phase = self.run.as_ref().map(|run| run.phase);
                if let Some(run) = self.run.as_mut() {
                    run.update(&mut self.input, FIXED_STEP);
                    auto_advance_dialogue |= std::mem::take(&mut run.dialogue_auto_advance);
                }
                let phase_now = self.run.as_ref().map(|run| run.phase);
                if phase_now != old_phase {
                    changed = true;
                }
                let pending = self
                    .run
                    .as_mut()
                    .map(|run| std::mem::take(&mut run.pending_items))
                    .unwrap_or_default();
                if !pending.is_empty() {
                    self.collect_items(pending);
                }
                let sfx = self
                    .run
                    .as_mut()
                    .map(|run| std::mem::take(&mut run.pending_sfx))
                    .unwrap_or_default();
                for name in sfx {
                    self.audio.play_sfx(name);
                }
            }
            if steps > 0 {
                changed = true;
            }
            if auto_advance_dialogue {
                self.dialogue_next();
                changed = true;
            }
            let phase = self.run.as_ref().map(|run| run.phase);
            match phase {
                Some(RunPhase::BossEntering)
                    if phase_at_poll_start != Some(RunPhase::BossEntering) =>
                {
                    self.dialogue_page = 0;
                    if let Some(run) = self.run.as_ref() {
                        self.audio
                            .play_bgm(STAGES[run.stage.min(STAGES.len() - 1)].boss_bgm);
                    }
                }
                Some(RunPhase::Cleared) if self.screen == Screen::Playing => self.finish_run(true),
                Some(RunPhase::Failed) if self.screen == Screen::Playing => self.finish_run(false),
                _ => {}
            }
            self.input.special = false;
            tx.wake_after(Duration::ZERO);
        } else {
            self.last_clock = Some(now);
            self.accumulator = 0.0;
        }
        changed
    }

    fn collect_items(&mut self, items: Vec<CollectedItem>) {
        for item in items {
            match item {
                CollectedItem::Heal => self.audio.play_sfx("sfx_heal"),
                CollectedItem::Power | CollectedItem::Sp => self.audio.play_sfx("sfx_item"),
                CollectedItem::Orb(orb) => {
                    if !self.save.owned_orbs.contains(&orb) {
                        self.save.owned_orbs.push(orb);
                    }
                    self.save.equipped_orb = orb;
                    self.audio.play_sfx("sfx_item");
                }
            }
        }
        save::save(&self.save);
    }

    pub fn start_from_title(&mut self) {
        self.audio.play_bgm("title");
        if self.save.story_seen {
            self.screen = Screen::StageSelect;
        } else {
            self.screen = Screen::Story;
            self.story_page = 0;
        }
    }

    pub fn story_next(&mut self) {
        let page_count = story_pages(self.save.language).len();
        if self.story_page + 1 < page_count {
            self.story_page += 1;
        } else {
            self.save.story_seen = true;
            save::save(&self.save);
            self.screen = Screen::StageSelect;
        }
        self.audio.play_sfx("sfx_select");
    }

    pub fn open_title(&mut self) {
        self.screen = Screen::Title;
        self.run = None;
        self.paused = false;
        self.audio.play_bgm("title");
        self.audio.play_sfx("sfx_select");
    }

    pub fn open_stages(&mut self) {
        self.screen = Screen::StageSelect;
        self.audio.play_sfx("sfx_select");
    }

    pub fn open_shop(&mut self) {
        self.screen = Screen::Shop;
        self.audio.play_sfx("sfx_select");
    }

    pub fn open_controls(&mut self) {
        self.screen = Screen::Controls;
        self.audio.play_sfx("sfx_select");
    }

    pub fn toggle_language(&mut self) {
        self.save.language = match self.save.language {
            Language::Japanese => Language::English,
            Language::English => Language::Japanese,
        };
        self.notice.clear();
        self.notice_timer = 0.0;
        save::save(&self.save);
        self.audio.play_sfx("sfx_select");
    }

    pub fn start_stage(&mut self, stage: usize) {
        if stage > self.save.unlocked_stage.min(4) {
            return;
        }
        let power_bonus = self.save.power_stock;
        let sp_bonus = self.save.sp_stock;
        let healing_bonus = self.save.healing_stock;
        self.save.power_stock = 0;
        self.save.sp_stock = 0;
        self.save.healing_stock = 0;
        save::save(&self.save);
        self.run = Some(Run::new(
            stage,
            self.save.equipped_orb,
            power_bonus,
            sp_bonus,
            healing_bonus,
        ));
        self.screen = Screen::Playing;
        self.paused = false;
        self.accumulator = 0.0;
        self.last_clock = None;
        self.audio.play_bgm(stage_bgm(stage));
        self.audio.play_sfx("sfx_select");
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == Screen::Playing {
            self.paused = !self.paused;
            self.audio.play_sfx("sfx_select");
            if self.paused {
                self.audio.pause_all();
            } else {
                self.audio.resume_current();
            }
        }
    }

    pub fn dialogue_next(&mut self) {
        let language = self.save.language;
        let Some(run) = self.run.as_mut() else { return };
        if run.phase != RunPhase::BossDialogue || run.dialogue_anger_timer > 0.0 {
            return;
        }
        run.dialogue_auto_advance = false;
        run.dialogue_auto_timer = 0.6;
        let pages = dialogue_script(language, run.stage);
        if self.dialogue_page + 1 < pages.len() {
            self.dialogue_page += 1;
            if pages[self.dialogue_page].triggers_ambush {
                run.trigger_dialogue_ambush();
            }
        } else {
            run.phase = RunPhase::Boss;
            run.enemy_bullets.clear();
            run.player_bullets.clear();
            run.telegraph = None;
            if let Some(boss) = run.boss.as_mut() {
                boss.mode = BossMode::CutIn;
                boss.mode_timer = 0.0;
                boss.spell_index = 0;
                boss.spell_segment = 0;
                boss.segment_timer = 0.0;
                boss.fire_timer = 0.0;
                boss.safe_lane_x = GAME_WIDTH * 0.5;
            }
            self.paused = false;
            self.last_clock = None;
            self.audio.resume_current();
        }
        self.audio.play_sfx("sfx_select");
    }

    pub fn finish_run(&mut self, cleared: bool) {
        let Some(run) = self.run.as_ref() else { return };
        self.result_cleared = cleared;
        self.result_score = run.score;
        let banked = if cleared { run.score } else { run.score / 2 };
        self.save.score += banked;
        if cleared {
            let stage = run.stage.min(4);
            if stage < self.save.cleared_stages.len() {
                self.save.cleared_stages[stage] = true;
            }
            if stage < self.save.best_scores.len() {
                self.save.best_scores[stage] = self.save.best_scores[stage].max(run.score);
            }
            if stage < 4 {
                self.save.unlocked_stage = self.save.unlocked_stage.max(stage + 1);
            }
        }
        save::save(&self.save);
        if cleared && run.stage == 4 {
            self.screen = Screen::Ending;
        } else {
            self.screen = Screen::Results;
        }
        self.audio.stop_bgm();
    }

    pub fn retry_stage(&mut self) {
        if let Some(run) = self.run.as_ref() {
            let stage = run.stage;
            self.start_stage(stage);
        }
    }

    pub fn buy_heal(&mut self) {
        if self.save.score >= 800 {
            self.save.score -= 800;
            self.save.healing_stock = (self.save.healing_stock + 1).min(5);
            self.notice(tr(self.save.language, TextKey::HealPurchased));
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice(tr(self.save.language, TextKey::HealMissing));
        }
    }

    pub fn buy_power(&mut self) {
        if self.save.score >= 1400 {
            self.save.score -= 1400;
            self.save.power_stock = (self.save.power_stock + 1).min(4);
            self.notice(tr(self.save.language, TextKey::PowerPurchased));
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice(tr(self.save.language, TextKey::PowerMissing));
        }
    }

    pub fn buy_sp(&mut self) {
        if self.save.score >= 1000 {
            self.save.score -= 1000;
            self.save.sp_stock = (self.save.sp_stock + 1).min(4);
            self.notice(tr(self.save.language, TextKey::SpPurchased));
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice(tr(self.save.language, TextKey::SpMissing));
        }
    }

    pub fn buy_orb(&mut self, orb: Orb) {
        if self.save.owned_orbs.contains(&orb) {
            self.save.equipped_orb = orb;
            let template = tr(self.save.language, TextKey::OrbBoundTemplate);
            self.notice(template.replacen("{}", orb_name(self.save.language, orb), 1));
            self.audio.play_sfx("sfx_select");
            save::save(&self.save);
        } else if self.save.score >= orb.cost() {
            self.save.score -= orb.cost();
            self.save.owned_orbs.push(orb);
            self.save.equipped_orb = orb;
            let template = tr(self.save.language, TextKey::OrbPurchasedTemplate);
            self.notice(template.replacen("{}", orb_name(self.save.language, orb), 1));
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            let template = tr(self.save.language, TextKey::OrbNeedsTemplate);
            let message = template
                .replacen("{}", orb_name(self.save.language, orb), 1)
                .replacen("{}", &orb.cost().to_string(), 1);
            self.notice(message);
        }
    }

    pub fn notice(&mut self, message: impl Into<String>) {
        self.notice = message.into();
        self.notice_timer = 2.5;
    }

    pub fn key_down(&mut self, event: &KeyEvent, _tx: &mut Tx) -> bool {
        // Shift は単独キーではなく修飾キーとして届くため、イベントの mods から読む
        self.input.focus = event.mods.shift;
        match &event.key {
            Key::Left => self.input.left = true,
            Key::Right => self.input.right = true,
            Key::Up => self.input.up = true,
            Key::Down => self.input.down = true,
            Key::Escape => {
                if self.screen == Screen::Playing {
                    self.toggle_pause();
                    return true;
                }
                if matches!(
                    self.screen,
                    Screen::StageSelect | Screen::Shop | Screen::Controls | Screen::Story
                ) {
                    self.open_title();
                    return true;
                }
            }
            Key::Enter => {
                let in_dialogue = self.screen == Screen::Dialogue
                    || self
                        .run
                        .as_ref()
                        .is_some_and(|run| run.phase == RunPhase::BossDialogue);
                if in_dialogue {
                    self.dialogue_next();
                    return true;
                }
            }
            Key::Text(text) => {
                let lower = text.to_ascii_lowercase();
                match lower.as_str() {
                    "z" | "j" => self.input.fire = true,
                    "x" | "k" => {
                        if self.input.special_armed {
                            self.input.special_requested = true;
                            self.input.special_armed = false;
                        }
                    }
                    "shift" => self.input.focus = true,
                    " " if self.screen == Screen::Dialogue
                        || self
                            .run
                            .as_ref()
                            .is_some_and(|run| run.phase == RunPhase::BossDialogue) =>
                    {
                        self.dialogue_next();
                        return true;
                    }
                    "p" if self.screen == Screen::Playing => {
                        self.toggle_pause();
                        return true;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.screen == Screen::Playing
    }

    pub fn key_up(&mut self, event: &KeyEvent) -> bool {
        self.input.focus = event.mods.shift;
        match &event.key {
            Key::Left => self.input.left = false,
            Key::Right => self.input.right = false,
            Key::Up => self.input.up = false,
            Key::Down => self.input.down = false,
            Key::Text(text) => match text.to_ascii_lowercase().as_str() {
                "z" | "j" => self.input.fire = false,
                "x" | "k" => self.input.special_armed = true,
                "shift" => self.input.focus = false,
                _ => {}
            },
            _ => {}
        }
        self.screen == Screen::Playing
    }

    pub fn focus_drag(&mut self, phase: Phase, x: f32, y: f32) {
        match phase {
            Phase::Down => {
                self.input.focus = true;
                self.focus_drag_position = Some((x, y));
            }
            Phase::Move => {
                self.input.focus = true;
                if let Some((last_x, last_y)) = self.focus_drag_position {
                    let dx = x - last_x;
                    let dy = y - last_y;
                    if let Some(run) = self.run.as_mut() {
                        run.player.target_x = (run.player.x + dx).clamp(24.0, GAME_WIDTH - 24.0);
                        run.player.target_y = (run.player.y + dy).clamp(72.0, GAME_HEIGHT - 34.0);
                        run.player.move_touch = true;
                    }
                }
                self.focus_drag_position = Some((x, y));
            }
            Phase::Up => {
                self.input.focus = false;
                self.focus_drag_position = None;
                if let Some(run) = self.run.as_mut() {
                    run.player.move_touch = false;
                }
            }
        }
    }

    pub fn pointer_drag(&mut self, phase: Phase, x: f32, y: f32) {
        let Some(run) = self.run.as_mut() else { return };
        match phase {
            Phase::Down => {
                run.player.move_touch = true;
                run.player.target_x = x;
                run.player.target_y = y;
                self.input.pointer_fire = true;
            }
            Phase::Move => {
                run.player.move_touch = true;
                run.player.target_x = x;
                run.player.target_y = y;
                self.input.pointer_fire = true;
            }
            Phase::Up => {
                run.player.move_touch = false;
                self.input.pointer_fire = false;
            }
        }
    }
}

pub fn stage_bgm(stage: usize) -> &'static str {
    match stage {
        0 => "stage_tea_garden",
        1 => "stage_card_clockwork",
        2 => "stage_mirror_library",
        3 => "stage_queen_palace",
        _ => "stage_wonderland_abyss",
    }
}
