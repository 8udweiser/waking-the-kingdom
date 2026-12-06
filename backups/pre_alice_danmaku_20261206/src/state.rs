use std::time::Duration;

use rune::{Key, KeyEvent, Phase, Tx};

use crate::assets::Assets;
use crate::audio::AudioManager;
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
            paused: false,
        }
    }
}

impl GameState {
    pub fn setup(&mut self, waker: rune::Waker) {
        self.assets = Some(Assets::new(waker));
    }

    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        if self.notice_timer > 0.0 {
            self.notice_timer -= FIXED_STEP;
            if self.notice_timer <= 0.0 {
                self.notice.clear();
                changed = true;
            }
        }

        if self.screen == Screen::Playing && !self.paused {
            let last = self.last_clock.replace(now).unwrap_or(now);
            let delta = ((now - last).max(0.0) as f32).min(0.25);
            self.accumulator += delta;
            let mut steps = 0;
            while self.accumulator >= FIXED_STEP && steps < 8 {
                self.accumulator -= FIXED_STEP;
                steps += 1;
                let old_phase = self.run.as_ref().map(|run| run.phase);
                if let Some(run) = self.run.as_mut() {
                    run.update(&self.input, FIXED_STEP);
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
            let phase = self.run.as_ref().map(|run| run.phase);
            match phase {
                Some(RunPhase::BossDialogue) if self.screen == Screen::Playing => {
                    self.screen = Screen::Dialogue;
                    self.dialogue_page = 0;
                    self.audio.stop_bgm();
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
        if self.story_page + 1 < STORY_PAGES.len() {
            self.story_page += 1;
        } else {
            self.save.story_seen = true;
            save::save(&self.save);
            self.screen = Screen::StageSelect;
        }
        self.audio.play_sfx("sfx_select");
    }

    pub fn open_stages(&mut self) {
        self.screen = Screen::StageSelect;
    }

    pub fn open_shop(&mut self) {
        self.screen = Screen::Shop;
    }

    pub fn open_controls(&mut self) {
        self.screen = Screen::Controls;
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
            if self.paused {
                self.audio.pause_all();
            } else {
                self.audio.resume_current();
            }
        }
    }

    pub fn dialogue_next(&mut self) {
        let Some(run) = self.run.as_mut() else { return };
        let pages = STAGES[run.stage.min(STAGES.len() - 1)].dialogue;
        if self.dialogue_page + 1 < pages.len() {
            self.dialogue_page += 1;
        } else {
            run.phase = RunPhase::Boss;
            self.screen = Screen::Playing;
            self.paused = false;
            self.last_clock = None;
            let boss_bgm = STAGES[run.stage.min(STAGES.len() - 1)].boss_bgm;
            self.audio.play_bgm(boss_bgm);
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
            self.notice("Healing reserve +1 (up to 40 HP)");
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice("Not enough score for a healing reserve");
        }
    }

    pub fn buy_power(&mut self) {
        if self.save.score >= 1400 {
            self.save.score -= 1400;
            self.save.power_stock = (self.save.power_stock + 1).min(4);
            self.notice("Power reserve +1");
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice("Not enough score for Power");
        }
    }

    pub fn buy_sp(&mut self) {
        if self.save.score >= 1000 {
            self.save.score -= 1000;
            self.save.sp_stock = (self.save.sp_stock + 1).min(4);
            self.notice("SP reserve +1 (60 starting SP)");
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice("Not enough score for SP");
        }
    }

    pub fn buy_orb(&mut self, orb: Orb) {
        if self.save.owned_orbs.contains(&orb) {
            self.save.equipped_orb = orb;
            self.notice(format!("{} bound to the staff", orb.name()));
            self.audio.play_sfx("sfx_select");
            save::save(&self.save);
        } else if self.save.score >= orb.cost() {
            self.save.score -= orb.cost();
            self.save.owned_orbs.push(orb);
            self.save.equipped_orb = orb;
            self.notice(format!("{} purchased and bound", orb.name()));
            self.audio.play_sfx("sfx_item");
            save::save(&self.save);
        } else {
            self.notice(format!("{} needs {} score", orb.name(), orb.cost()));
        }
    }

    pub fn notice(&mut self, message: impl Into<String>) {
        self.notice = message.into();
        self.notice_timer = 2.5;
    }

    pub fn key_down(&mut self, event: &KeyEvent, _tx: &mut Tx) -> bool {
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
            }
            Key::Enter => {
                if self.screen == Screen::Dialogue {
                    self.dialogue_next();
                    return true;
                }
            }
            Key::Text(text) => {
                let lower = text.to_ascii_lowercase();
                match lower.as_str() {
                    "z" | "j" => self.input.fire = true,
                    "x" | "k" => self.input.special = true,
                    "shift" => self.input.focus = true,
                    " " if self.screen == Screen::Dialogue => {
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
        match &event.key {
            Key::Left => self.input.left = false,
            Key::Right => self.input.right = false,
            Key::Up => self.input.up = false,
            Key::Down => self.input.down = false,
            Key::Text(text) => match text.to_ascii_lowercase().as_str() {
                "z" | "j" => self.input.fire = false,
                "x" | "k" => self.input.special = false,
                "shift" => self.input.focus = false,
                _ => {}
            },
            _ => {}
        }
        self.screen == Screen::Playing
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
