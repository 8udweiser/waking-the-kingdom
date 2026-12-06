use std::f32::consts::PI;

use rune::{Color, color::oklch};

use crate::model::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectedItem {
    Heal,
    Power,
    Sp,
    Orb(Orb),
}

pub struct BulletPool {
    pub active: Vec<bool>,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub radius: Vec<f32>,
    pub damage: Vec<f32>,
    pub color: Vec<Color>,
    pub kind: Vec<BulletKind>,
    pub angle: Vec<f32>,
    pub spin: Vec<f32>,
    pub age: Vec<f32>,
    pub life: Vec<f32>,
    pub homing: Vec<f32>,
    cursor: usize,
}

impl BulletPool {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            active: vec![false; capacity],
            x: vec![0.0; capacity],
            y: vec![0.0; capacity],
            vx: vec![0.0; capacity],
            vy: vec![0.0; capacity],
            radius: vec![4.0; capacity],
            damage: vec![8.0; capacity],
            color: vec![Color::WHITE; capacity],
            kind: vec![BulletKind::Orb; capacity],
            angle: vec![0.0; capacity],
            spin: vec![0.0; capacity],
            age: vec![0.0; capacity],
            life: vec![8.0; capacity],
            homing: vec![0.0; capacity],
            cursor: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.active.len()
    }

    pub fn count(&self) -> usize {
        self.active.iter().filter(|active| **active).count()
    }

    pub fn clear(&mut self) {
        self.active.fill(false);
    }

    pub fn spawn(
        &mut self,
        x: f32,
        y: f32,
        angle: f32,
        speed: f32,
        radius: f32,
        damage: f32,
        color: Color,
        kind: BulletKind,
        life: f32,
        spin: f32,
        homing: f32,
    ) -> bool {
        let capacity = self.len();
        if capacity == 0 {
            return false;
        }
        for offset in 0..capacity {
            let index = (self.cursor + offset) % capacity;
            if !self.active[index] {
                self.cursor = (index + 1) % capacity;
                self.active[index] = true;
                self.x[index] = x;
                self.y[index] = y;
                self.vx[index] = angle.cos() * speed;
                self.vy[index] = angle.sin() * speed;
                self.radius[index] = radius;
                self.damage[index] = damage;
                self.color[index] = color;
                self.kind[index] = kind;
                self.angle[index] = angle;
                self.spin[index] = spin;
                self.age[index] = 0.0;
                self.life[index] = life;
                self.homing[index] = homing;
                return true;
            }
        }
        false
    }
}

pub struct Run {
    pub stage: usize,
    pub phase: RunPhase,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub items: Vec<Item>,
    pub enemy_bullets: BulletPool,
    pub player_bullets: BulletPool,
    pub boss: Option<Boss>,
    pub elapsed: f32,
    pub wave_elapsed: f32,
    pub spawn_timer: f32,
    pub spawn_index: u32,
    pub score: u64,
    pub combo: u32,
    pub combo_timer: f32,
    pub shake: f32,
    pub flash: f32,
    pub spell_flash: f32,
    pub dialogue_index: usize,
    pub dialogue_elapsed: f32,
    pub dialogue_auto_timer: f32,
    pub dialogue_auto_advance: bool,
    pub dialogue_anger_timer: f32,
    pub dialogue_anger_cooldown: f32,
    pub dialogue_anger_count: u32,
    pub telegraph: Option<Telegraph>,
    pub orb: Orb,
    pub pending_items: Vec<CollectedItem>,
    pub pending_sfx: Vec<&'static str>,
}

impl Run {
    pub fn new(
        stage: usize,
        orb: Orb,
        power_bonus: u32,
        sp_bonus: u32,
        healing_bonus: u32,
    ) -> Self {
        let mut player = Player::default();
        player.power = (1 + power_bonus).min(5);
        player.sp = (100.0 + sp_bonus as f32 * 60.0).min(player.max_sp);
        player.hp = (100.0 + healing_bonus as f32 * 40.0).min(player.max_hp);
        Self {
            stage,
            phase: RunPhase::Waves,
            player,
            enemies: (0..MAX_ENEMIES).map(|_| Enemy::default()).collect(),
            items: (0..MAX_ITEMS).map(|_| Item::default()).collect(),
            enemy_bullets: BulletPool::with_capacity(MAX_ENEMY_BULLETS),
            player_bullets: BulletPool::with_capacity(MAX_PLAYER_BULLETS),
            boss: None,
            elapsed: 0.0,
            wave_elapsed: 0.0,
            spawn_timer: 0.6,
            spawn_index: 0,
            score: 0,
            combo: 0,
            combo_timer: 0.0,
            shake: 0.0,
            flash: 0.0,
            spell_flash: 0.0,
            dialogue_index: 0,
            dialogue_elapsed: 0.0,
            dialogue_auto_timer: 0.6,
            dialogue_auto_advance: false,
            dialogue_anger_timer: 0.0,
            dialogue_anger_cooldown: 0.0,
            dialogue_anger_count: 0,
            telegraph: None,
            orb,
            pending_items: Vec::new(),
            pending_sfx: Vec::new(),
        }
    }

    pub fn update(&mut self, input: &mut InputState, dt: f32) {
        if !matches!(
            self.phase,
            RunPhase::Waves | RunPhase::BossEntering | RunPhase::BossDialogue | RunPhase::Boss
        ) {
            return;
        }
        self.elapsed += dt;
        self.wave_elapsed += dt;
        self.shake = (self.shake - dt * 3.5).max(0.0);
        self.flash = (self.flash - dt * 3.0).max(0.0);
        self.spell_flash = (self.spell_flash - dt * 2.4).max(0.0);
        if self.combo_timer > 0.0 {
            self.combo_timer -= dt;
            if self.combo_timer <= 0.0 {
                self.combo = 0;
            }
        }

        self.update_player(input, dt);
        self.update_spawning(dt);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_player_bullets(dt);
        self.update_enemy_bullets(dt);
        self.resolve_player_bullets();
        self.resolve_enemy_bullets();
        self.resolve_body_collisions();
        self.update_items(dt);
        if self.phase == RunPhase::BossDialogue {
            if self.dialogue_anger_timer > 0.0 || self.telegraph.is_some() || !input.fire {
                self.dialogue_auto_timer = 0.6;
            } else {
                self.dialogue_auto_timer -= dt;
                if self.dialogue_auto_timer <= 0.0 {
                    self.dialogue_auto_advance = true;
                    self.dialogue_auto_timer = 0.6;
                }
            }
        } else {
            self.dialogue_auto_timer = 0.6;
            self.dialogue_auto_advance = false;
        }
    }

    fn update_player(&mut self, input: &mut InputState, dt: f32) {
        let speed = if input.focus { 135.0 } else { 270.0 };
        let mut dx = f32::from(input.right) - f32::from(input.left);
        let mut dy = f32::from(input.down) - f32::from(input.up);
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            dx /= len;
            dy /= len;
            self.player.x += dx * speed * dt;
            self.player.y += dy * speed * dt;
        } else if self.player.move_touch {
            let tx = self.player.target_x - self.player.x;
            let ty = self.player.target_y - self.player.y;
            let distance = (tx * tx + ty * ty).sqrt();
            let step = (speed * 1.65 * dt).min(distance);
            if distance > 0.5 {
                self.player.x += tx / distance * step;
                self.player.y += ty / distance * step;
            }
        }
        self.player.x = self.player.x.clamp(24.0, GAME_WIDTH - 24.0);
        self.player.y = self.player.y.clamp(72.0, GAME_HEIGHT - 34.0);
        self.player.focused = input.focus;
        if self.player.invulnerable > 0 {
            self.player.invulnerable -= 1;
        }
        self.player.fire_cooldown = (self.player.fire_cooldown - dt).max(0.0);
        self.player.spell_cooldown = (self.player.spell_cooldown - dt).max(0.0);
        self.player.sp = (self.player.sp + self.orb.sp_rate() * dt).min(self.player.max_sp);

        if input.fire || input.pointer_fire {
            self.fire_normal();
        }
        if input.special_requested
            && self.player.spell_cooldown <= 0.0
            && self.cast_special()
        {
            input.special_requested = false;
        }
        self.update_player_spell();
    }

    fn fire_normal(&mut self) {
        if self.player.fire_cooldown > 0.0 {
            return;
        }
        let power = self.player.power;
        let damage = 13.0 + (power.saturating_sub(1) as f32) * 2.2;
        let focused = self.player.focused;
        let x = self.player.x;
        let y = self.player.y - 34.0;
        let aim = self.aim_angle();
        match self.orb {
            Orb::AzureRose => {
                let spread = if focused { 0.08 } else { 0.16 };
                let count: u32 = if power >= 4 {
                    5
                } else if power >= 2 {
                    3
                } else {
                    2
                };
                for index in 0..count {
                    let offset = index as f32 - (count.saturating_sub(1) as f32) * 0.5;
                    self.player_bullets.spawn(
                        x + offset * 8.0,
                        y,
                        -PI / 2.0 + offset * spread,
                        650.0,
                        7.0,
                        damage,
                        oklch(0.78, 0.15, 330.0),
                        BulletKind::Orb,
                        4.0,
                        5.0,
                        0.0,
                    );
                }
            }
            Orb::ChronoGear => {
                let spread = if focused { 0.035 } else { 0.085 };
                let count: u32 = if power >= 3 { 3 } else { 2 };
                for index in 0..count {
                    let offset = index as f32 - (count.saturating_sub(1) as f32) * 0.5;
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset * spread,
                        720.0,
                        6.0,
                        damage + 2.0,
                        oklch(0.82, 0.14, 82.0),
                        BulletKind::Needle,
                        4.0,
                        9.0,
                        0.0,
                    );
                }
            }
            Orb::MirrorPrism => {
                let count: u32 = if power >= 4 { 3 } else { 2 };
                for index in 0..count {
                    let offset = index as f32 - (count.saturating_sub(1) as f32) * 0.5;
                    self.player_bullets.spawn(
                        x + offset * 4.0,
                        y,
                        -PI / 2.0 + offset * 0.035,
                        900.0,
                        3.5,
                        damage + 5.0,
                        oklch(0.9, 0.13, 210.0),
                        BulletKind::Needle,
                        3.5,
                        14.0,
                        0.0,
                    );
                }
            }
            Orb::CrimsonCrown => {
                let count: u32 = if power >= 3 { 3 } else { 2 };
                for index in 0..count {
                    let offset = index as f32 - (count.saturating_sub(1) as f32) * 0.5;
                    self.player_bullets.spawn(
                        x + offset * 10.0,
                        y,
                        -PI / 2.0 + offset * 0.11,
                        520.0,
                        10.0,
                        damage + 7.0,
                        oklch(0.72, 0.18, 24.0),
                        BulletKind::Heavy,
                        4.5,
                        2.0,
                        0.0,
                    );
                }
            }
        }
        self.player.fire_cooldown = (0.135 - (power.saturating_sub(1) as f32) * 0.009).max(0.075);
        self.pending_sfx.push("sfx_shot");
    }

    fn cast_special(&mut self) -> bool {
        if self.player.sp < self.orb.sp_cost() || self.player.active_spell.is_some() {
            return false;
        }
        self.player.sp -= self.orb.sp_cost();
        self.player.spell_cooldown = 0.65;
        self.spell_flash = 1.0;
        self.shake = 0.9;
        self.flash = self.flash.max(0.25);
        self.pending_sfx.push("spell_trump");
        self.pending_sfx.push("sfx_item");
        self.player.active_spell = Some(PlayerSpellState {
            orb: self.orb,
            ticks_elapsed: 0,
            total_ticks: 84,
            base_aim: self.aim_angle(),
        });
        true
    }

    fn update_player_spell(&mut self) {
        let Some(mut spell) = self.player.active_spell else {
            return;
        };
        if spell.ticks_elapsed % 5 == 0 {
            self.fire_player_spell_volley(&spell);
            if spell.ticks_elapsed % 15 == 0 {
                self.pending_sfx.push("sfx_shot");
            }
        }
        spell.ticks_elapsed = spell.ticks_elapsed.saturating_add(1);
        self.player.active_spell = (spell.ticks_elapsed < spell.total_ticks).then_some(spell);
    }

    fn fire_player_spell_volley(&mut self, spell: &PlayerSpellState) {
        let tick = spell.ticks_elapsed as f32;
        let phase = tick * 0.19;
        let x = self.player.x;
        let y = self.player.y - 28.0;
        let aim = spell.base_aim;
        match spell.orb {
            Orb::AzureRose => {
                for petal in 0..6 {
                    let angle = petal as f32 * TAU / 6.0 + phase;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        410.0,
                        7.0,
                        20.0,
                        oklch(0.84, 0.17, 325.0 + petal as f32 * 8.0),
                        BulletKind::Card,
                        4.0,
                        7.0,
                        0.0,
                    );
                }
                for offset in [-0.08, 0.08] {
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset,
                        620.0,
                        6.0,
                        24.0,
                        oklch(0.90, 0.15, 345.0),
                        BulletKind::Orb,
                        4.0,
                        4.0,
                        0.0,
                    );
                }
            }
            Orb::ChronoGear => {
                for needle in 0..8 {
                    let angle = needle as f32 * TAU / 8.0 - phase * 0.8;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        480.0,
                        5.0,
                        22.0,
                        oklch(0.86, 0.15, 75.0 + needle as f32 * 5.0),
                        BulletKind::Needle,
                        4.0,
                        12.0,
                        0.0,
                    );
                }
                for offset in [-0.12, 0.0, 0.12] {
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset,
                        700.0,
                        5.0,
                        25.0,
                        oklch(0.90, 0.14, 95.0),
                        BulletKind::Needle,
                        4.0,
                        12.0,
                        0.0,
                    );
                }
            }
            Orb::MirrorPrism => {
                for ray in 0..6 {
                    let angle =
                        ray as f32 * TAU / 6.0 + phase * if ray % 2 == 0 { 1.0 } else { -1.0 };
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        590.0,
                        4.0,
                        28.0,
                        oklch(0.92, 0.13, 195.0 + ray as f32 * 12.0),
                        BulletKind::Needle,
                        4.0,
                        15.0,
                        0.0,
                    );
                }
                for offset in [-0.05, 0.0, 0.05] {
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset,
                        900.0,
                        4.0,
                        34.0,
                        oklch(0.94, 0.12, 220.0),
                        BulletKind::Needle,
                        4.0,
                        16.0,
                        0.0,
                    );
                }
            }
            Orb::CrimsonCrown => {
                for card in 0..8 {
                    let angle = card as f32 * TAU / 8.0 + phase * 0.65;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        430.0,
                        9.0,
                        29.0,
                        oklch(0.77, 0.20, 15.0 + card as f32 * 6.0),
                        BulletKind::Card,
                        4.5,
                        9.0,
                        0.0,
                    );
                }
                for offset in [-0.18, -0.09, 0.0, 0.09, 0.18] {
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset,
                        610.0,
                        8.0,
                        38.0,
                        oklch(0.88, 0.17, 35.0),
                        BulletKind::Heavy,
                        4.0,
                        5.0,
                        0.0,
                    );
                }
            }
        }
    }

    fn aim_angle(&self) -> f32 {
        let target = if let Some(boss) = self.boss {
            (boss.x, boss.y)
        } else {
            self.enemies
                .iter()
                .find(|enemy| enemy.active)
                .map(|enemy| (enemy.x, enemy.y))
                .unwrap_or((self.player.x, 100.0))
        };
        (target.1 - self.player.y).atan2(target.0 - self.player.x)
    }

    fn update_spawning(&mut self, dt: f32) {
        if self.phase != RunPhase::Waves {
            return;
        }
        let wave_limit = 36.0 + self.stage as f32 * 4.0;
        if self.wave_elapsed >= wave_limit {
            self.phase = RunPhase::BossEntering;
            self.dialogue_index = 0;
            self.dialogue_elapsed = 0.0;
            self.dialogue_auto_timer = 0.6;
            self.telegraph = None;
            for enemy in &mut self.enemies {
                enemy.active = false;
            }
            self.enemy_bullets.clear();
            self.player_bullets.clear();
            return;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer > 0.0 {
            return;
        }
        let active_cap = if self.stage >= 3 { 4 } else { 3 };
        let active_count = self.enemies.iter().filter(|enemy| enemy.active).count();
        if active_count >= active_cap {
            self.spawn_timer = 0.25;
            return;
        }
        self.spawn_timer = (1.55 - self.stage as f32 * 0.07).max(1.20);
        let kind = STAGES[self.stage.min(STAGES.len() - 1)].enemy;
        let unit = pseudo_random(self.spawn_index + self.stage as u32 * 97);
        let x = 55.0 + unit * 430.0;
        self.spawn_enemy(kind, x, -55.0);
        self.spawn_index += 1;
    }

    fn spawn_enemy(&mut self, kind: EnemyKind, x: f32, y: f32) {
        let Some(enemy) = self.enemies.iter_mut().find(|enemy| !enemy.active) else {
            return;
        };
        let stage_hp = 1.0 + self.stage as f32 * 0.35;
        enemy.active = true;
        enemy.kind = kind;
        enemy.variant = match (self.spawn_index + self.stage as u32) % 4 {
            0 => EnemyVariant::Swift,
            1 => EnemyVariant::Armored,
            _ => EnemyVariant::Normal,
        };
        enemy.x = x;
        enemy.y = y;
        enemy.vx = x;
        enemy.vy = 45.0 + self.stage as f32 * 4.0;
        enemy.hp = match kind {
            EnemyKind::TeaFairy => 34.0 * stage_hp,
            EnemyKind::CardSoldier => 48.0 * stage_hp,
            EnemyKind::ClockRabbit => 44.0 * stage_hp,
            EnemyKind::CheshireWitch => 54.0 * stage_hp,
            EnemyKind::MirrorDoll => 58.0 * stage_hp,
        };
        let (hp_multiplier, speed_multiplier) = match enemy.variant {
            EnemyVariant::Normal => (1.0, 1.0),
            EnemyVariant::Swift => (0.80, 1.35),
            EnemyVariant::Armored => (1.70, 0.75),
        };
        enemy.hp *= hp_multiplier;
        enemy.vy *= speed_multiplier;
        enemy.max_hp = enemy.hp;
        enemy.radius = match kind {
            EnemyKind::TeaFairy => 23.0,
            EnemyKind::CardSoldier => 27.0,
            EnemyKind::ClockRabbit => 26.0,
            EnemyKind::CheshireWitch => 29.0,
            EnemyKind::MirrorDoll => 30.0,
        };
        enemy.radius *= match enemy.variant {
            EnemyVariant::Normal => 1.0,
            EnemyVariant::Swift => 0.85,
            EnemyVariant::Armored => 1.22,
        };
        enemy.age = 0.0;
        enemy.fire_timer = 1.2 + pseudo_random(index_seed(self.spawn_index)) * 0.9;
        enemy.pattern_timer = 0.0;
        enemy.phase = 0;
        enemy.is_card = false;
        enemy.card_angle = 0.0;
        enemy.hit_flash = 0;
    }

    fn update_enemies(&mut self, dt: f32) {
        for index in 0..self.enemies.len() {
            let mut enemy = self.enemies[index];
            if !enemy.active {
                continue;
            }
            enemy.age += dt;
            enemy.fire_timer -= dt;
            enemy.pattern_timer += dt;
            if enemy.hit_flash > 0 {
                enemy.hit_flash -= 1;
            }
            match enemy.kind {
                EnemyKind::TeaFairy => {
                    enemy.x = enemy.vx + (enemy.age * 2.1).sin() * 105.0;
                    enemy.y += enemy.vy * dt;
                }
                EnemyKind::CardSoldier => {
                    if !enemy.is_card {
                        if enemy.y < 145.0 {
                            enemy.y += enemy.vy * dt;
                        }
                        if enemy.age > 3.4 && enemy.y >= 140.0 {
                            enemy.is_card = true;
                            let dx = self.player.x - enemy.x;
                            let dy = self.player.y - enemy.y;
                            let length = (dx * dx + dy * dy).sqrt().max(1.0);
                            let charge_speed = match enemy.variant {
                                EnemyVariant::Normal => 350.0,
                                EnemyVariant::Swift => 440.0,
                                EnemyVariant::Armored => 285.0,
                            };
                            enemy.vx = dx / length * charge_speed;
                            enemy.vy = dy / length * charge_speed;
                            enemy.card_angle = dy.atan2(dx);
                        }
                    } else {
                        enemy.x += enemy.vx * dt;
                        enemy.y += enemy.vy * dt;
                        enemy.card_angle = enemy.vy.atan2(enemy.vx);
                    }
                }
                EnemyKind::ClockRabbit => {
                    let chase = (self.player.x - enemy.x) * 0.45;
                    enemy.vx = (enemy.age * 4.2).sin() * 80.0 + chase;
                    enemy.x = (enemy.x + enemy.vx * dt).clamp(24.0, GAME_WIDTH - 24.0);
                    enemy.y += enemy.vy * dt;
                }
                EnemyKind::CheshireWitch => {
                    enemy.x = GAME_WIDTH * 0.5 + (enemy.age * 1.55).sin() * 190.0;
                    enemy.y += 32.0 * dt;
                    if enemy.pattern_timer > 3.5 {
                        enemy.pattern_timer = 0.0;
                        enemy.x = 70.0
                            + pseudo_random(index_seed(self.spawn_index) + enemy.age as u32)
                                * 400.0;
                        enemy.y = 105.0 + pseudo_random(index_seed(self.spawn_index) + 7) * 100.0;
                    }
                }
                EnemyKind::MirrorDoll => {
                    enemy.x = GAME_WIDTH * 0.5 + (enemy.age * 1.2).sin() * 150.0;
                    enemy.y = 170.0 + (enemy.age * 1.9).sin() * 92.0;
                }
            }

            if enemy.fire_timer <= 0.0 && !enemy.is_card {
                let aim = (self.player.y - enemy.y).atan2(self.player.x - enemy.x);
                let (interval, speed, offsets, color, kind): (f32, f32, &[f32], Color, BulletKind) =
                    match enemy.kind {
                        EnemyKind::TeaFairy => (
                            1.85,
                            195.0,
                            &[0.0],
                            oklch(0.82, 0.13, 155.0),
                            BulletKind::Orb,
                        ),
                        EnemyKind::CardSoldier => (
                            1.90,
                            215.0,
                            &[0.0],
                            oklch(0.78, 0.16, 45.0),
                            BulletKind::Card,
                        ),
                        EnemyKind::ClockRabbit => (
                            1.75,
                            205.0,
                            &[0.0],
                            oklch(0.88, 0.13, 82.0),
                            BulletKind::Needle,
                        ),
                        EnemyKind::CheshireWitch => (
                            2.00,
                            200.0,
                            &[-0.07, 0.07],
                            oklch(0.78, 0.17, 305.0),
                            BulletKind::Orb,
                        ),
                        EnemyKind::MirrorDoll => (
                            2.10,
                            225.0,
                            &[-0.10, 0.0, 0.10],
                            oklch(0.88, 0.13, 210.0),
                            BulletKind::Needle,
                        ),
                    };
                let (interval, speed, offsets): (f32, f32, &[f32]) = match enemy.variant {
                    EnemyVariant::Normal => (interval, speed, offsets),
                    EnemyVariant::Swift => (interval * 0.75, speed * 1.20, &[-0.035, 0.035]),
                    EnemyVariant::Armored => (interval * 1.20, speed * 0.90, &[-0.09, 0.09]),
                };
                enemy.fire_timer = interval;
                for offset in offsets {
                    self.spawn_enemy_bullet(
                        enemy.x,
                        enemy.y + 15.0,
                        aim + offset,
                        speed,
                        6.0,
                        8.0 + self.stage as f32,
                        color,
                        kind,
                    );
                }
            }
            if enemy.y > GAME_HEIGHT + 80.0 {
                enemy.active = false;
            }
            self.enemies[index] = enemy;
        }
    }

    fn update_boss(&mut self, dt: f32) {
        if self.phase == RunPhase::BossEntering {
            if self.boss.is_none() {
                let mut boss = self.make_boss(self.stage);
                boss.y = -120.0;
                self.boss = Some(boss);
            }
            let Some(mut boss) = self.boss else { return };
            boss.age += dt;
            let progress = (boss.age / 1.65).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            boss.x = GAME_WIDTH * 0.5 + (boss.age * 2.0).sin() * 24.0;
            boss.y = -120.0 + 275.0 * eased;
            if progress >= 1.0 {
                boss.y = 155.0;
                self.phase = RunPhase::BossDialogue;
                self.dialogue_elapsed = 0.0;
                self.dialogue_auto_timer = 0.6;
                self.dialogue_anger_timer = 0.0;
                self.dialogue_anger_cooldown = 0.0;
                self.dialogue_anger_count = 0;
            }
            self.boss = Some(boss);
            return;
        }

        if self.phase == RunPhase::BossDialogue {
            let Some(mut boss) = self.boss else { return };
            boss.age += dt;
            boss.x = GAME_WIDTH * 0.5 + (boss.age * 0.85).sin() * 82.0;
            boss.y = 155.0 + (boss.age * 1.3).sin() * 10.0;
            self.dialogue_elapsed += dt;
            self.dialogue_anger_cooldown = (self.dialogue_anger_cooldown - dt).max(0.0);
            if self.dialogue_anger_timer > 0.0 {
                self.dialogue_anger_timer = (self.dialogue_anger_timer - dt).max(0.0);
                self.dialogue_auto_timer = 0.6;
            }
            self.update_dialogue_telegraph(dt);
            self.boss = Some(boss);
            return;
        }

        if self.phase != RunPhase::Boss {
            return;
        }
        if self.boss.is_none() {
            self.boss = Some(self.make_boss(self.stage));
        }
        let Some(mut boss) = self.boss else { return };
        if boss.mode == BossMode::CutIn && boss.mode_timer <= 0.0 {
            self.prepare_cut_in(&mut boss);
        }
        boss.age += dt;
        boss.mode_timer += dt;
        boss.fire_timer -= dt;
        if boss.hit_flash > 0 {
            boss.hit_flash -= 1;
        }
        let was_enraged = boss.enraged;
        boss.enraged = boss.max_hp > 0.0 && boss.hp / boss.max_hp < 0.65;
        if boss.enraged && !was_enraged {
            self.pending_sfx.push("spell_trump");
            self.pending_sfx.push("sfx_hit");
            self.flash = self.flash.max(0.55);
            self.shake = self.shake.max(1.0);
        }
        // 常に動き続ける不規則な移動。プレイヤーの位置へ寄ってくるため、
        // 一箇所に留まると狙い撃ちされやすい。
        let track = if boss.kind == 4 { 0.90 } else { 0.55 };
        let target_x = GAME_WIDTH * 0.5 * (1.0 - track) + self.player.x * track;
        let sway_x = (boss.age * 1.9).sin() * 70.0
            + (boss.age * 4.7 + 2.1).cos() * 42.0
            + (boss.age * 0.9).sin() * 28.0;
        let sway_y = (boss.age * 1.3).cos() * 20.0 + (boss.age * 3.1).sin() * 12.0;
        let travel_extra = if boss.kind == 4 { 30.0 } else { 0.0 };
        boss.x = (target_x + sway_x).clamp(60.0 + travel_extra, GAME_WIDTH - 60.0 - travel_extra);
        boss.y = (150.0 + sway_y).clamp(95.0, 215.0);

        match boss.mode {
            BossMode::CutIn => {
                if boss.mode_timer >= CUT_IN_DURATION {
                    boss.mode = BossMode::Spell;
                    boss.mode_timer = 0.0;
                    boss.spell_segment = 0;
                    boss.segment_timer = 0.0;
                    boss.fire_timer = 0.05;
                    boss.volley = 0;
                }
            }
            BossMode::Normal => {
                if boss.fire_timer <= 0.0 {
                    self.fire_boss_normal(&boss);
                    boss.fire_timer = if boss.enraged { 0.40 } else { 0.58 };
                }
                if boss.mode_timer >= NORMAL_DURATION {
                    self.prepare_cut_in(&mut boss);
                }
            }
            BossMode::Spell => {
                boss.segment_timer += dt;
                // 安全レーンに籠る棒立ちを咎める追撃（通常スペルとは別経路）
                boss.hunt_timer -= dt;
                if boss.hunt_timer <= 0.0 {
                    boss.hunt_timer = if boss.kind == 4 { 2.6 } else { 4.0 };
                    self.fire_hunt_volley(&boss);
                }
                if boss.fire_timer <= 0.0 {
                    let spell = spell_for_slot(boss.kind, boss.spell_index);
                    self.fire_spell_pattern(&mut boss, spell);
                    boss.volley = boss.volley.wrapping_add(1);
                    // 最終ボス：必殺中にさらに必殺（超弾幕）を重ねて発射
                    if boss.kind == 4 && boss.volley % 4 == 0 {
                        self.fire_final_double_spell(&mut boss);
                    }
                    let base_rate = if boss.kind == 4 { 0.085 } else { 0.14 };
                    boss.fire_timer = if boss.enraged {
                        base_rate * 0.78
                    } else {
                        base_rate
                    };
                }
                let segment_duration = if boss.kind == 4 {
                    1.35
                } else {
                    SEGMENT_DURATION
                };
                if boss.segment_timer >= segment_duration {
                    boss.segment_timer = 0.0;
                    boss.spell_segment += 1;
                    let segment_count = if boss.spell_index % 2 == 0 { 5 } else { 6 };
                    if boss.spell_segment >= segment_count {
                        boss.mode = BossMode::FinisherLine;
                        boss.mode_timer = 0.0;
                        boss.fire_timer = 999.0;
                    }
                }
            }
            BossMode::FinisherLine => {
                if boss.mode_timer >= FINISHER_DURATION {
                    boss.mode = BossMode::Normal;
                    boss.mode_timer = 0.0;
                    boss.fire_timer = 0.45;
                    boss.spell_index = boss.spell_index.wrapping_add(1);
                }
            }
        }
        self.boss = Some(boss);
    }

    pub fn trigger_dialogue_ambush(&mut self) {
        if self.phase != RunPhase::BossDialogue
            || self.telegraph.is_some()
            || self.dialogue_anger_timer > 0.0
        {
            return;
        }
        let Some(boss) = self.boss else { return };
        let angle = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        self.telegraph = Some(Telegraph {
            source: TelegraphSource::ScenarioAmbush,
            x: boss.x,
            y: boss.y + 25.0,
            angle,
            timer: 0.65,
            duration: 0.65,
        });
        self.dialogue_auto_timer = 0.6;
    }

    pub fn trigger_player_hit_anger(&mut self) {
        if self.phase != RunPhase::BossDialogue
            || self.telegraph.is_some()
            || self.dialogue_anger_timer > 0.0
            || self.dialogue_anger_cooldown > 0.0
        {
            return;
        }
        let Some(boss) = self.boss else { return };
        self.dialogue_anger_count = self.dialogue_anger_count.saturating_add(1);
        self.dialogue_anger_timer = 1.25;
        self.dialogue_anger_cooldown = 2.8;
        self.dialogue_auto_timer = 0.6;
        let angle = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        self.telegraph = Some(Telegraph {
            source: TelegraphSource::PlayerHitCounter,
            x: boss.x,
            y: boss.y + 25.0,
            angle,
            timer: 0.65,
            duration: 0.65,
        });
    }

    fn update_dialogue_telegraph(&mut self, dt: f32) {
        let Some(boss) = self.boss else { return };
        let Some(mut telegraph) = self.telegraph else {
            return;
        };
        telegraph.x = boss.x;
        telegraph.y = boss.y + 25.0;
        telegraph.timer -= dt;
        if telegraph.timer > 0.0 {
            self.telegraph = Some(telegraph);
            return;
        }
        let offsets: &[f32] = match telegraph.source {
            TelegraphSource::ScenarioAmbush => &[-0.075, 0.0, 0.075],
            TelegraphSource::PlayerHitCounter => &[-0.14, -0.07, 0.0, 0.07, 0.14],
        };
        for offset in offsets {
            self.spawn_enemy_bullet(
                boss.x,
                boss.y + 25.0,
                telegraph.angle + offset,
                if telegraph.source == TelegraphSource::PlayerHitCounter {
                    345.0
                } else {
                    315.0
                },
                6.0,
                9.0,
                oklch(0.88, 0.19, 22.0),
                BulletKind::BossCard,
            );
        }
        self.telegraph = None;
    }

    fn make_boss(&self, stage: usize) -> Boss {
        let max_hp = match stage {
            0 => 8400.0,
            1 => 11200.0,
            2 => 14400.0,
            3 => 18400.0,
            _ => 60000.0, // 最終ボス（全ボスを2倍にした上で最大HP）
        };
        Boss {
            kind: stage,
            hp: max_hp,
            max_hp,
            radius: if stage == 4 { 62.0 } else { 54.0 },
            ..Boss::default()
        }
    }

    fn prepare_cut_in(&mut self, boss: &mut Boss) {
        const LANES: [f32; 3] = [86.0, 270.0, 454.0];
        boss.mode = BossMode::CutIn;
        boss.mode_timer = 0.0;
        boss.spell_segment = 0;
        boss.segment_timer = 0.0;
        boss.fire_timer = 999.0;
        boss.safe_lane_x = LANES[(boss.spell_index + boss.kind) % LANES.len()];
        boss.hunt_timer = 2.0;
        // カットイン演出中も既存の弾幕はそのまま残す（全消去しない）
        self.telegraph = None;
        self.pending_sfx.push("spell_trump");
        self.pending_sfx.push("sfx_select");
        self.flash = self.flash.max(0.45);
        self.shake = self.shake.max(0.9);
    }

    fn fire_boss_normal(&mut self, boss: &Boss) {
        let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        let fan: &[f32] = if boss.enraged {
            &[-0.22, -0.11, 0.0, 0.11, 0.22]
        } else {
            &[-0.12, 0.0, 0.12]
        };
        for offset in fan {
            self.spawn_boss_bullet(
                boss,
                boss.x,
                boss.y + 18.0,
                aim + offset,
                245.0 + boss.kind as f32 * 12.0,
                6.0,
                10.0,
                oklch(0.86, 0.15, 45.0 + boss.kind as f32 * 42.0),
                BulletKind::BossNeedle,
            );
        }
        let count = 12 + boss.kind as u32 * 2;
        for shot in 0..count {
            self.spawn_boss_bullet(
                boss,
                boss.x,
                boss.y,
                shot as f32 * TAU / count as f32 + boss.age * 0.35,
                145.0 + boss.kind as f32 * 10.0,
                7.0,
                10.0,
                oklch(0.82, 0.14, 150.0 + boss.kind as f32 * 35.0),
                BulletKind::BossOrb,
            );
        }
    }

    fn fire_spell_pattern(&mut self, boss: &mut Boss, spell: SpellKind) {
        let segment = boss.spell_segment;
        let volley = boss.volley as f32;
        let rage = boss.enraged;
        match spell {
            SpellKind::TeaWaltzRing => {
                let count = if rage { 34 } else { 28 };
                let rotation = volley * 0.16 + segment as f32 * 0.31;
                for layer in 0..2 {
                    for shot in 0..count {
                        let angle = shot as f32 * TAU / count as f32
                            + rotation * if layer == 0 { 1.0 } else { -0.72 };
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            angle,
                            150.0 + layer as f32 * 48.0 + segment as f32 * 8.0,
                            7.0 + layer as f32,
                            11.0,
                            oklch(
                                0.84,
                                0.15,
                                150.0 + segment as f32 * 18.0 + layer as f32 * 45.0,
                            ),
                            if layer == 0 {
                                BulletKind::BossPetal
                            } else {
                                BulletKind::BossOrb
                            },
                        );
                    }
                }
            }
            SpellKind::SugarCrossSpiral => {
                let arms = if rage { 8 } else { 6 };
                for direction in [-1.0, 1.0] {
                    for arm in 0..arms {
                        for bead in 0..3 {
                            let angle = volley * 0.23 * direction
                                + arm as f32 * TAU / arms as f32
                                + segment as f32 * 0.19
                                + bead as f32 * 0.075 * direction;
                            self.spawn_boss_bullet(
                                boss,
                                boss.x,
                                boss.y,
                                angle,
                                165.0 + bead as f32 * 26.0,
                                5.5 + bead as f32,
                                11.0,
                                oklch(0.88, 0.14, 72.0 + bead as f32 * 24.0),
                                if bead == 2 {
                                    BulletKind::BossStar
                                } else {
                                    BulletKind::BossNeedle
                                },
                            );
                        }
                    }
                }
            }
            SpellKind::ClockworkPendulum => {
                let columns = 12;
                for column in 0..columns {
                    let x = 22.5 + column as f32 * 45.0;
                    let wave = (volley * 0.22 + column as f32 * 0.48).sin();
                    self.spawn_boss_bullet(
                        boss,
                        x,
                        -18.0,
                        PI / 2.0 + wave * 0.10,
                        190.0 + segment as f32 * 12.0,
                        6.5,
                        11.0,
                        oklch(0.86, 0.14, 74.0 + segment as f32 * 9.0),
                        BulletKind::BossCard,
                    );
                }
                for shot in 0..7 {
                    let angle = PI / 2.0 + (volley * 0.32).sin() * 0.9 + (shot as f32 - 3.0) * 0.08;
                    self.spawn_boss_bullet(
                        boss,
                        boss.x,
                        boss.y,
                        angle,
                        245.0,
                        5.0,
                        12.0,
                        oklch(0.92, 0.12, 95.0),
                        BulletKind::BossNeedle,
                    );
                }
            }
            SpellKind::TwelveHourNeedle => {
                let count = if rage { 26 } else { 22 };
                for layer in 0..2 {
                    for shot in 0..count {
                        let angle = shot as f32 * TAU / count as f32
                            + volley * if layer == 0 { 0.11 } else { -0.08 }
                            + layer as f32 * PI / count as f32;
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            angle,
                            175.0 + layer as f32 * 85.0 + segment as f32 * 8.0,
                            5.5,
                            12.0,
                            oklch(0.88, 0.15, 55.0 + layer as f32 * 45.0),
                            if layer == 0 {
                                BulletKind::BossNeedle
                            } else {
                                BulletKind::BossStar
                            },
                        );
                    }
                }
            }
            SpellKind::MirrorCorridor => {
                for side in [0.0, 1.0] {
                    let origin_x = if side == 0.0 { 20.0 } else { GAME_WIDTH - 20.0 };
                    let base = if side == 0.0 { 0.74 } else { PI - 0.74 };
                    for shot in 0..11 {
                        let offset = (shot as f32 - 5.0) * 0.065;
                        self.spawn_boss_bullet(
                            boss,
                            origin_x,
                            125.0 + segment as f32 * 22.0,
                            base + offset + (volley * 0.15).sin() * 0.08,
                            210.0 + (shot % 3) as f32 * 22.0,
                            6.0,
                            12.0,
                            oklch(0.86, 0.15, 205.0 + side * 95.0),
                            if shot % 2 == 0 {
                                BulletKind::BossNeedle
                            } else {
                                BulletKind::BossPetal
                            },
                        );
                    }
                }
            }
            SpellKind::CheshireCrescent => {
                let count = if rage { 32 } else { 26 };
                let tilt = (volley * 0.18 + segment as f32 * 0.4).sin() * 0.32;
                for shot in 0..count {
                    let fraction = shot as f32 / (count - 1) as f32;
                    let angle = 0.18 + fraction * (PI - 0.36) + tilt;
                    let speed = 145.0 + (shot % 6) as f32 * 20.0 + segment as f32 * 7.0;
                    self.spawn_boss_bullet(
                        boss,
                        boss.x,
                        boss.y + 12.0,
                        angle,
                        speed,
                        6.0 + (shot % 3) as f32,
                        12.0,
                        oklch(0.82, 0.17, 290.0 + fraction * 55.0),
                        if shot % 3 == 0 {
                            BulletKind::BossWave
                        } else {
                            BulletKind::BossPetal
                        },
                    );
                }
            }
            SpellKind::CrimsonCurtain => {
                let columns = 11;
                for column in 0..columns {
                    let x = 25.0 + column as f32 * 49.0;
                    self.spawn_boss_bullet(
                        boss,
                        x,
                        -22.0 - (column % 2) as f32 * 32.0,
                        PI / 2.0,
                        205.0 + segment as f32 * 13.0,
                        7.5,
                        13.0,
                        oklch(0.76, 0.20, 18.0 + segment as f32 * 7.0),
                        BulletKind::BossCard,
                    );
                }
                if boss.volley % 2 == 0 {
                    let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
                    for shot in 0..9 {
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            aim + (shot as f32 - 4.0) * 0.12,
                            245.0,
                            7.0,
                            13.0,
                            oklch(0.86, 0.18, 355.0),
                            BulletKind::BossPetal,
                        );
                    }
                }
            }
            SpellKind::RoyalGuillotine => {
                for side in [-1.0, 1.0] {
                    let origin_x = if side < 0.0 { 12.0 } else { GAME_WIDTH - 12.0 };
                    let target_x = if side < 0.0 { GAME_WIDTH - 50.0 } else { 50.0 };
                    let base = (GAME_HEIGHT - 120.0).atan2(target_x - origin_x);
                    for shot in 0..9 {
                        self.spawn_boss_bullet(
                            boss,
                            origin_x,
                            105.0 + segment as f32 * 15.0,
                            base + (shot as f32 - 4.0) * 0.055 + (volley * 0.12).sin() * 0.06,
                            265.0 + shot as f32 * 6.0,
                            5.5,
                            14.0,
                            oklch(0.82, 0.20, 12.0 + shot as f32 * 3.0),
                            BulletKind::BossNeedle,
                        );
                    }
                }
                for shot in 0..14 {
                    self.spawn_boss_bullet(
                        boss,
                        boss.x,
                        boss.y,
                        shot as f32 * TAU / 14.0 - volley * 0.14,
                        150.0,
                        8.0,
                        13.0,
                        oklch(0.76, 0.20, 350.0),
                        BulletKind::BossCard,
                    );
                }
            }
            SpellKind::AbyssKaleidoscope => {
                let count = if rage { 40 } else { 34 };
                for layer in 0..2 {
                    for shot in 0..count {
                        let angle = shot as f32 * TAU / count as f32
                            + volley * if layer == 0 { 0.19 } else { -0.15 }
                            + segment as f32 * 0.22;
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            angle,
                            140.0 + layer as f32 * 58.0 + segment as f32 * 8.0,
                            5.5 + layer as f32,
                            14.0,
                            oklch(
                                0.86,
                                0.16,
                                185.0 + layer as f32 * 145.0 + segment as f32 * 11.0,
                            ),
                            match (shot + layer) % 3 {
                                0 => BulletKind::BossStar,
                                1 => BulletKind::BossPetal,
                                _ => BulletKind::BossWave,
                            },
                        );
                    }
                }
                if boss.volley % 3 == 0 {
                    for column in 0..12 {
                        self.spawn_boss_bullet(
                            boss,
                            22.5 + column as f32 * 45.0,
                            -20.0,
                            PI / 2.0,
                            215.0,
                            6.5,
                            14.0,
                            oklch(0.90, 0.16, 320.0),
                            BulletKind::BossCard,
                        );
                    }
                }
            }
            SpellKind::ZeroRulebookStorm => {
                let arms = if rage { 9 } else { 8 };
                for arm in 0..arms {
                    for bead in 0..4 {
                        let angle = volley * 0.27
                            + arm as f32 * TAU / arms as f32
                            + bead as f32 * 0.09
                            + segment as f32 * 0.16;
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            angle,
                            155.0 + bead as f32 * 24.0,
                            5.5 + (bead % 2) as f32 * 2.0,
                            15.0,
                            oklch(0.86, 0.18, 180.0 + bead as f32 * 45.0),
                            match bead {
                                0 => BulletKind::BossNeedle,
                                1 => BulletKind::BossPetal,
                                2 => BulletKind::BossStar,
                                _ => BulletKind::BossWave,
                            },
                        );
                    }
                }
                if boss.volley % 2 == 0 {
                    for column in 0..12 {
                        self.spawn_boss_bullet(
                            boss,
                            22.5 + column as f32 * 45.0,
                            -25.0 - (column % 3) as f32 * 25.0,
                            PI / 2.0 + (volley * 0.18 + column as f32).sin() * 0.055,
                            220.0 + segment as f32 * 9.0,
                            7.0,
                            15.0,
                            oklch(0.82, 0.19, 25.0 + column as f32 * 7.0),
                            BulletKind::BossCard,
                        );
                    }
                }
                if boss.volley % 4 == 0 {
                    for shot in 0..20 {
                        self.spawn_boss_bullet(
                            boss,
                            boss.x,
                            boss.y,
                            shot as f32 * TAU / 20.0 - volley * 0.21,
                            185.0,
                            7.0,
                            15.0,
                            oklch(0.90, 0.16, 330.0),
                            BulletKind::BossOrb,
                        );
                    }
                }
            }
        }

        // 共通の追い打ち：自機狙いの扇＋時差リングで、立ち止まるプレイヤーを咎める
        let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        let spread = if rage { 9 } else { 7 };
        for shot in 0..spread {
            let offset = (shot as f32 - (spread - 1) as f32 * 0.5) * 0.11;
            self.spawn_boss_bullet(
                boss,
                boss.x,
                boss.y,
                aim + offset,
                225.0 + segment as f32 * 12.0,
                5.5,
                12.0,
                oklch(0.92, 0.13, 320.0 + shot as f32 * 4.0),
                BulletKind::BossNeedle,
            );
        }
        if boss.volley % 3 == 0 {
            for shot in 0..14 {
                self.spawn_boss_bullet(
                    boss,
                    boss.x,
                    boss.y,
                    shot as f32 * TAU / 14.0 + volley * 0.13,
                    120.0,
                    8.0,
                    13.0,
                    oklch(0.8, 0.16, 200.0),
                    BulletKind::BossOrb,
                );
            }
        }
    }

    /// 最終ボス専用：必殺技中にさらに重ねて発射する「超弾幕」。
    /// 多方向に広がり、かつプレイヤーに向かって曲がるhoming弾を混ぜることで
    /// 回避を極めて困難にする。
    fn fire_final_double_spell(&mut self, boss: &mut Boss) {
        let burst = (boss.volley / 4) as u32;
        // 回転方向を発動ごとに反転させ、弾幕が「途中で逆回転」して見えるようにする
        let direction = if burst % 2 == 0 { 1.0 } else { -1.0 };
        let count = 30;
        for i in 0..count {
            let angle = i as f32 * TAU / count as f32 + boss.age * 1.6 * direction;
            let speed = 105.0 + (i % 6) as f32 * 32.0;
            self.spawn_boss_bullet(
                boss,
                boss.x,
                boss.y,
                angle,
                speed,
                7.0,
                13.0,
                oklch(0.86, 0.18, 260.0 + i as f32 * 9.0),
                BulletKind::BossWave,
            );
        }
        // 発射後に自機へ向きを変える追尾弾（不規則に曲がる）
        let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        for (i, offset) in [-0.48, -0.30, -0.15, 0.0, 0.15, 0.30, 0.48]
            .into_iter()
            .enumerate()
        {
            self.spawn_boss_bullet_homing(
                boss,
                boss.x,
                boss.y,
                aim + offset,
                150.0 + (i % 3) as f32 * 30.0,
                6.5,
                15.0,
                oklch(0.92, 0.14, 340.0 + i as f32 * 8.0),
                BulletKind::BossStar,
                1.4 + (i % 3) as f32 * 0.5,
            );
        }
        // 左右からのクロスファイアで退路を塞ぐ
        if boss.volley % 8 == 0 {
            for side in [0.0, 1.0] {
                let x = if side == 0.0 { 8.0 } else { GAME_WIDTH - 8.0 };
                let angle = if side == 0.0 { 0.18 } else { PI - 0.18 };
                for shot in 0..5 {
                    self.spawn_boss_bullet(
                        boss,
                        x,
                        160.0 + shot as f32 * 46.0,
                        angle + (shot as f32 - 2.0) * 0.05,
                        230.0,
                        6.0,
                        14.0,
                        oklch(0.84, 0.20, 15.0),
                        BulletKind::BossNeedle,
                    );
                }
            }
            self.pending_sfx.push("sfx_hit");
            self.flash = self.flash.max(0.35);
            self.shake = self.shake.max(0.8);
        }
    }

    /// 自機狙いの追撃弾。あえて安全レーンのフィルタを通さないことで、
    /// 同じ場所に立ち続けるだけでは回避できないようにする。
    fn fire_hunt_volley(&mut self, boss: &Boss) {
        let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        let count = if boss.kind == 4 { 7 } else { 5 };
        for shot in 0..count {
            let offset = (shot as f32 - (count - 1) as f32 * 0.5) * 0.14;
            let wobble = (boss.age * 2.7 + shot as f32).sin() * 0.08;
            self.enemy_bullets.spawn(
                boss.x,
                boss.y,
                aim + offset + wobble,
                165.0 + (shot % 3) as f32 * 26.0,
                6.0,
                12.0,
                oklch(0.92, 0.15, 350.0 - shot as f32 * 6.0),
                BulletKind::BossStar,
                BOSS_BULLET_LIFE,
                kind_spin(BulletKind::BossStar),
                0.45,
            );
        }
        self.pending_sfx.push("sfx_hit");
        self.flash = self.flash.max(0.25);
        self.shake = self.shake.max(0.5);
    }

    fn spawn_boss_bullet_homing(
        &mut self,
        boss: &Boss,
        x: f32,
        y: f32,
        angle: f32,
        speed: f32,
        radius: f32,
        damage: f32,
        color: Color,
        kind: BulletKind,
        homing: f32,
    ) {
        let speed = speed * (1.12 + boss.kind as f32 * 0.02);
        let vx = angle.cos() * speed;
        let vy = angle.sin() * speed;
        if hits_safe_lane(x, y, vx, vy, radius, BOSS_BULLET_LIFE, boss.safe_lane_x) {
            return;
        }
        self.enemy_bullets.spawn(
            x,
            y,
            angle,
            speed,
            radius,
            damage,
            color,
            kind,
            BOSS_BULLET_LIFE,
            kind_spin(kind),
            homing,
        );
    }

    fn spawn_boss_bullet(
        &mut self,
        boss: &Boss,
        x: f32,
        y: f32,
        angle: f32,
        speed: f32,
        radius: f32,
        damage: f32,
        color: Color,
        kind: BulletKind,
    ) {
        let speed = speed * (1.12 + boss.kind as f32 * 0.02);
        let vx = angle.cos() * speed;
        let vy = angle.sin() * speed;
        if hits_safe_lane(x, y, vx, vy, radius, BOSS_BULLET_LIFE, boss.safe_lane_x) {
            return;
        }
        self.spawn_enemy_bullet(x, y, angle, speed, radius, damage, color, kind);
    }

    fn update_player_bullets(&mut self, dt: f32) {
        for index in 0..self.player_bullets.len() {
            if !self.player_bullets.active[index] {
                continue;
            }
            self.player_bullets.x[index] += self.player_bullets.vx[index] * dt;
            self.player_bullets.y[index] += self.player_bullets.vy[index] * dt;
            self.player_bullets.angle[index] += self.player_bullets.spin[index] * dt;
            self.player_bullets.age[index] += dt;
            if self.player_bullets.y[index] < -80.0
                || self.player_bullets.x[index] < -80.0
                || self.player_bullets.x[index] > GAME_WIDTH + 80.0
                || self.player_bullets.age[index] > self.player_bullets.life[index]
            {
                self.player_bullets.active[index] = false;
            }
        }
    }

    fn update_enemy_bullets(&mut self, dt: f32) {
        for index in 0..self.enemy_bullets.len() {
            if !self.enemy_bullets.active[index] {
                continue;
            }
            let homing = self.enemy_bullets.homing[index];
            if homing > 0.0 {
                let aim = (self.player.y - self.enemy_bullets.y[index])
                    .atan2(self.player.x - self.enemy_bullets.x[index]);
                let current = self.enemy_bullets.vy[index].atan2(self.enemy_bullets.vx[index]);
                let mut delta = (aim - current + PI).rem_euclid(TAU) - PI;
                delta *= homing * dt;
                let angle = current + delta;
                let speed = (self.enemy_bullets.vx[index] * self.enemy_bullets.vx[index]
                    + self.enemy_bullets.vy[index] * self.enemy_bullets.vy[index])
                    .sqrt();
                self.enemy_bullets.vx[index] = angle.cos() * speed;
                self.enemy_bullets.vy[index] = angle.sin() * speed;
            }
            self.enemy_bullets.x[index] += self.enemy_bullets.vx[index] * dt;
            self.enemy_bullets.y[index] += self.enemy_bullets.vy[index] * dt;
            self.enemy_bullets.angle[index] += self.enemy_bullets.spin[index] * dt;
            self.enemy_bullets.age[index] += dt;
            if self.enemy_bullets.y[index] < -100.0
                || self.enemy_bullets.y[index] > GAME_HEIGHT + 100.0
                || self.enemy_bullets.x[index] < -100.0
                || self.enemy_bullets.x[index] > GAME_WIDTH + 100.0
                || self.enemy_bullets.age[index] > self.enemy_bullets.life[index]
            {
                self.enemy_bullets.active[index] = false;
            }
        }
    }

    fn resolve_player_bullets(&mut self) {
        for bullet_index in 0..self.player_bullets.len() {
            if !self.player_bullets.active[bullet_index] {
                continue;
            }
            let bx = self.player_bullets.x[bullet_index];
            let by = self.player_bullets.y[bullet_index];
            let br = self.player_bullets.radius[bullet_index];
            let damage = self.player_bullets.damage[bullet_index];
            for enemy_index in 0..self.enemies.len() {
                if !self.enemies[enemy_index].active {
                    continue;
                }
                let enemy = self.enemies[enemy_index];
                if distance_sq(bx, by, enemy.x, enemy.y) <= (br + enemy.radius).powi(2) {
                    self.player_bullets.active[bullet_index] = false;
                    self.enemies[enemy_index].hp -= damage;
                    self.enemies[enemy_index].hit_flash = 4;
                    if self.enemies[enemy_index].hp <= 0.0 {
                        self.enemies[enemy_index].active = false;
                        self.add_score(120 + self.stage as u64 * 35);
                        self.maybe_drop_item(enemy.x, enemy.y);
                        self.pending_sfx.push("sfx_item");
                    }
                    break;
                }
            }
            if !self.player_bullets.active[bullet_index] {
                continue;
            }
            if let Some(mut boss) = self.boss {
                if distance_sq(bx, by, boss.x, boss.y) <= (br + boss.radius).powi(2) {
                    self.player_bullets.active[bullet_index] = false;
                    boss.hit_flash = 3;
                    if self.phase == RunPhase::BossDialogue {
                        self.trigger_player_hit_anger();
                    }
                    if self.phase == RunPhase::Boss {
                        boss.hp -= damage;
                        self.pending_sfx.push("sfx_hit");
                        if boss.hp <= 0.0 {
                            boss.hp = 0.0;
                            self.add_score(5000 + self.stage as u64 * 1800);
                            self.phase = RunPhase::Cleared;
                            self.enemy_bullets.clear();
                            self.player_bullets.clear();
                            self.maybe_drop_item(boss.x, boss.y + 40.0);
                            self.pending_sfx.push("spell_trump");
                            self.pending_sfx.push("sfx_heal");
                            self.pending_sfx.push("sfx_item");
                            self.flash = 1.0;
                            self.shake = 1.4;
                        }
                    }
                    self.boss = Some(boss);
                }
            }
        }
    }

    fn resolve_enemy_bullets(&mut self) {
        if self.player.invulnerable > 0 {
            return;
        }
        for index in 0..self.enemy_bullets.len() {
            if !self.enemy_bullets.active[index] {
                continue;
            }
            let hit_radius = if self.player.focused { 7.0 } else { 13.0 };
            if distance_sq(
                self.enemy_bullets.x[index],
                self.enemy_bullets.y[index],
                self.player.x,
                self.player.y,
            ) <= (self.enemy_bullets.radius[index] + hit_radius).powi(2)
            {
                self.enemy_bullets.active[index] = false;
                self.damage_player(self.enemy_bullets.damage[index]);
                break;
            }
        }
    }

    fn resolve_body_collisions(&mut self) {
        if self.player.invulnerable > 0 {
            return;
        }
        for index in 0..self.enemies.len() {
            if !self.enemies[index].active {
                continue;
            }
            let enemy = self.enemies[index];
            let radius = if enemy.is_card {
                20.0
            } else {
                enemy.radius * 0.72
            };
            if distance_sq(enemy.x, enemy.y, self.player.x, self.player.y)
                <= (radius + 11.0).powi(2)
            {
                self.enemies[index].active = false;
                self.add_score(80);
                self.damage_player(if enemy.is_card { 18.0 } else { 12.0 });
                break;
            }
        }
        if let Some(boss) = self.boss {
            if distance_sq(boss.x, boss.y, self.player.x, self.player.y)
                <= (boss.radius * 0.72 + 11.0).powi(2)
            {
                self.damage_player(16.0);
            }
        }
    }

    fn damage_player(&mut self, amount: f32) {
        if self.player.invulnerable > 0
            || !matches!(
                self.phase,
                RunPhase::Waves | RunPhase::BossEntering | RunPhase::BossDialogue | RunPhase::Boss
            )
        {
            return;
        }
        self.player.hp = (self.player.hp - amount).max(0.0);
        self.player.invulnerable = 60;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.shake = 0.85;
        self.flash = 0.8;
        self.pending_sfx.push("sfx_hit");
        if self.player.hp <= 0.0 {
            self.phase = RunPhase::Failed;
            self.enemy_bullets.clear();
        }
    }

    fn add_score(&mut self, amount: u64) {
        self.combo = (self.combo + 1).min(99);
        self.combo_timer = 2.5;
        let multiplier = 1.0 + (self.combo as f64 / 25.0).min(3.0);
        self.score += (amount as f64 * multiplier) as u64;
    }

    fn maybe_drop_item(&mut self, x: f32, y: f32) {
        let roll = pseudo_random(
            index_seed(self.spawn_index)
                + self.enemies.iter().filter(|enemy| !enemy.active).count() as u32,
        );
        let kind = if roll < 0.13 {
            ItemKind::Heal
        } else if roll < 0.18 {
            ItemKind::Power
        } else if roll < 0.23 {
            ItemKind::Sp
        } else {
            return;
        };
        self.spawn_item(kind, x, y, 0.0);
    }

    fn spawn_item(&mut self, kind: ItemKind, x: f32, y: f32, heal_amount: f32) {
        let Some(item) = self.items.iter_mut().find(|item| !item.active) else {
            return;
        };
        item.active = true;
        item.kind = kind;
        item.x = x;
        item.y = y;
        item.vx = heal_amount;
        item.vy = -80.0;
        item.age = 0.0;
    }

    fn update_items(&mut self, dt: f32) {
        for index in 0..self.items.len() {
            if !self.items[index].active {
                continue;
            }
            let mut item = self.items[index];
            item.age += dt;
            item.vy = (item.vy + 150.0 * dt).min(95.0);
            item.x += item.vx * dt;
            item.y += item.vy * dt;
            item.vx = (item.vx * 0.985).max(-95.0);
            let dx = self.player.x - item.x;
            let dy = self.player.y - item.y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance < 135.0 && distance > 0.1 {
                let pull = 300.0 * dt;
                item.x += dx / distance * pull;
                item.y += dy / distance * pull;
            }
            if distance < 30.0 {
                item.active = false;
                match item.kind {
                    ItemKind::Heal => {
                        let amount = if item.vx > 0.0 {
                            item.vx
                        } else {
                            15.0 + pseudo_random(index_seed(item.age as u32)) * 20.0
                        };
                        self.player.hp = (self.player.hp + amount).min(self.player.max_hp);
                        self.pending_items.push(CollectedItem::Heal);
                    }
                    ItemKind::Power => {
                        self.player.power = (self.player.power + 1).min(5);
                        self.pending_items.push(CollectedItem::Power);
                    }
                    ItemKind::Sp => {
                        self.player.sp = (self.player.sp + 60.0).min(self.player.max_sp);
                        self.pending_items.push(CollectedItem::Sp);
                    }
                    ItemKind::OrbAzureRose => {
                        self.pending_items.push(CollectedItem::Orb(Orb::AzureRose))
                    }
                    ItemKind::OrbChronoGear => {
                        self.pending_items.push(CollectedItem::Orb(Orb::ChronoGear))
                    }
                    ItemKind::OrbMirrorPrism => self
                        .pending_items
                        .push(CollectedItem::Orb(Orb::MirrorPrism)),
                    ItemKind::OrbCrimsonCrown => self
                        .pending_items
                        .push(CollectedItem::Orb(Orb::CrimsonCrown)),
                }
            }
            if item.y > GAME_HEIGHT + 40.0 || item.age > 14.0 {
                item.active = false;
            }
            self.items[index] = item;
        }
    }

    fn spawn_enemy_bullet(
        &mut self,
        x: f32,
        y: f32,
        angle: f32,
        speed: f32,
        radius: f32,
        damage: f32,
        color: Color,
        kind: BulletKind,
    ) {
        self.enemy_bullets.spawn(
            x,
            y,
            angle,
            speed,
            radius,
            damage,
            color,
            kind,
            10.0,
            kind_spin(kind),
            0.0,
        );
    }
}

const TAU: f32 = PI * 2.0;
const CUT_IN_DURATION: f32 = 2.2;
const NORMAL_DURATION: f32 = 3.0;
const FINISHER_DURATION: f32 = 1.8;
const SEGMENT_DURATION: f32 = 1.45;
const BOSS_BULLET_LIFE: f32 = 10.0;
const SAFE_LANE_HALF_WIDTH: f32 = 18.0;
const SAFE_LANE_MIN_Y: f32 = 320.0;
const SAFE_LANE_MAX_Y: f32 = GAME_HEIGHT - 34.0;
const PLAYER_HIT_RADIUS: f32 = 13.0;

fn kind_spin(kind: BulletKind) -> f32 {
    match kind {
        BulletKind::Card | BulletKind::BossCard => 7.0,
        BulletKind::Needle | BulletKind::BossNeedle => 11.0,
        BulletKind::BossPetal | BulletKind::BossWave => 4.0,
        BulletKind::BossStar => 9.0,
        _ => 3.0,
    }
}

pub fn hits_safe_lane(
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
    life: f32,
    safe_lane_x: f32,
) -> bool {
    if ![x, y, vx, vy, radius, life, safe_lane_x]
        .into_iter()
        .all(f32::is_finite)
    {
        return true;
    }
    let half_width = SAFE_LANE_HALF_WIDTH + PLAYER_HIT_RADIUS + radius;
    let y_padding = PLAYER_HIT_RADIUS + radius;
    let Some((tx0, tx1)) = slab_interval(x, vx, safe_lane_x - half_width, safe_lane_x + half_width)
    else {
        return false;
    };
    let Some((ty0, ty1)) = slab_interval(
        y,
        vy,
        SAFE_LANE_MIN_Y - y_padding,
        SAFE_LANE_MAX_Y + y_padding,
    ) else {
        return false;
    };
    let enter = tx0.max(ty0).max(0.0);
    let exit = tx1.min(ty1).min(life);
    enter <= exit
}

fn slab_interval(position: f32, velocity: f32, min: f32, max: f32) -> Option<(f32, f32)> {
    if velocity.abs() < 1e-6 {
        return (position >= min && position <= max).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let first = (min - position) / velocity;
    let second = (max - position) / velocity;
    Some((first.min(second), first.max(second)))
}

fn distance_sq(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = ax - bx;
    let dy = ay - by;
    dx * dx + dy * dy
}

fn index_seed(index: u32) -> u32 {
    index.wrapping_mul(747_796_405).wrapping_add(2_891_336_453)
}

fn pseudo_random(seed: u32) -> f32 {
    let mut value = seed;
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    value as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_run(stage: usize) -> Run {
        Run::new(stage, Orb::AzureRose, 0, 0, 0)
    }

    #[test]
    fn bullet_pool_fills_reuses_and_clears() {
        let mut pool = BulletPool::with_capacity(4);
        assert_eq!(pool.count(), 0);
        for index in 0..4 {
            assert!(pool.spawn(
                index as f32,
                0.0,
                0.0,
                120.0,
                5.0,
                10.0,
                Color::WHITE,
                BulletKind::Orb,
                3.0,
                0.0,
                0.0
            ));
        }
        assert_eq!(pool.count(), 4);
        assert!(!pool.spawn(
            0.0,
            0.0,
            0.0,
            1.0,
            1.0,
            1.0,
            Color::WHITE,
            BulletKind::Orb,
            1.0,
            0.0,
            0.0
        ));
        pool.clear();
        assert_eq!(pool.count(), 0);
        assert!(pool.spawn(
            0.0,
            0.0,
            0.0,
            1.0,
            1.0,
            1.0,
            Color::WHITE,
            BulletKind::Orb,
            1.0,
            0.0,
            0.0
        ));
    }

    #[test]
    fn damage_is_hp_based_and_grants_invulnerability() {
        let mut run = fresh_run(0);
        run.player.hp = 100.0;
        run.damage_player(12.0);
        assert!((run.player.hp - 88.0).abs() < 0.001);
        assert_eq!(run.player.invulnerable, 60);
        run.damage_player(12.0);
        assert!((run.player.hp - 88.0).abs() < 0.001);
        assert_eq!(run.phase, RunPhase::Waves);
    }

    #[test]
    fn zero_hp_fails_the_run() {
        let mut run = fresh_run(0);
        run.player.hp = 5.0;
        run.damage_player(20.0);
        assert_eq!(run.player.hp, 0.0);
        assert_eq!(run.phase, RunPhase::Failed);
    }

    #[test]
    fn healing_drop_restores_hp_and_reports_collection() {
        let mut run = fresh_run(0);
        run.player.hp = 50.0;
        run.spawn_item(ItemKind::Heal, run.player.x, run.player.y, 0.0);
        run.update_items(FIXED_STEP);
        assert!(run.player.hp > 50.0);
        assert!(run.player.hp <= run.player.max_hp);
        assert!(run.pending_items.contains(&CollectedItem::Heal));
    }

    #[test]
    fn power_and_sp_drops_raise_their_meters() {
        let mut run = fresh_run(0);
        run.player.power = 1;
        run.spawn_item(ItemKind::Power, run.player.x, run.player.y, 0.0);
        run.update_items(FIXED_STEP);
        assert_eq!(run.player.power, 2);

        run.player.sp = 100.0;
        run.spawn_item(ItemKind::Sp, run.player.x, run.player.y, 0.0);
        run.update_items(FIXED_STEP);
        assert!(run.player.sp >= 160.0);
    }

    #[test]
    fn card_soldier_transforms_into_a_charging_card() {
        let mut run = fresh_run(1);
        run.spawn_enemy(EnemyKind::CardSoldier, 270.0, 90.0);
        assert!(!run.enemies[0].is_card);
        for _ in 0..220 {
            run.update_enemies(FIXED_STEP);
        }
        assert!(run.enemies[0].is_card);
    }

    #[test]
    fn special_request_latches_until_a_step_can_cast_it() {
        let mut run = fresh_run(0);
        run.player.sp = run.player.max_sp;
        // poll may clear nothing now: a request that arrives between fixed steps must survive
        let mut input = InputState {
            special_requested: true,
            special_armed: false,
            ..InputState::default()
        };
        run.update_player(&mut input, FIXED_STEP);
        assert!(run.player.active_spell.is_some());
        assert!(!input.special_requested, "a successful cast consumes the request");

        // a failed cast (no SP) keeps the request so it is not silently dropped
        let mut run = fresh_run(0);
        run.player.sp = 0.0;
        let mut input = InputState {
            special_requested: true,
            special_armed: false,
            ..InputState::default()
        };
        run.update_player(&mut input, FIXED_STEP);
        assert!(run.player.active_spell.is_none());
        assert!(input.special_requested, "a failed cast must not consume the request");
    }

    #[test]
    fn special_spends_sp_and_scatters_cards() {
        let mut run = fresh_run(0);
        run.player.sp = run.player.max_sp;
        run.cast_special();
        let mut input = InputState::default();
        run.update_player(&mut input, FIXED_STEP);
        assert!(
            run.player.sp
                <= run.player.max_sp - Orb::AzureRose.sp_cost()
                    + Orb::AzureRose.sp_rate() * FIXED_STEP
                    + 0.001
        );
        assert!(run.player_bullets.count() >= 8);
        assert!(run.pending_sfx.contains(&"spell_trump"));

        run.player.sp = 10.0;
        let before = run.player_bullets.count();
        run.cast_special();
        assert_eq!(run.player_bullets.count(), before);
    }

    #[test]
    fn normal_fire_is_rate_limited_and_emits_shots() {
        let mut run = fresh_run(0);
        run.fire_normal();
        let after_first = run.player_bullets.count();
        assert!(after_first > 0);
        run.fire_normal();
        assert_eq!(run.player_bullets.count(), after_first);
        assert!(run.pending_sfx.contains(&"sfx_shot"));
    }

    #[test]
    fn player_shots_kill_enemies_and_add_score() {
        let mut run = fresh_run(0);
        run.spawn_enemy(EnemyKind::TeaFairy, run.player.x, run.player.y - 200.0);
        run.enemies[0].hp = 10.0;
        run.player_bullets.spawn(
            run.player.x,
            run.player.y - 200.0,
            -PI / 2.0,
            0.0,
            12.0,
            50.0,
            Color::WHITE,
            BulletKind::Orb,
            3.0,
            0.0,
            0.0,
        );
        run.resolve_player_bullets();
        assert!(!run.enemies[0].active);
        assert!(run.score > 0);
    }

    #[test]
    fn waves_end_in_boss_entrance_and_boss_fight_clears() {
        let mut run = fresh_run(0);
        run.wave_elapsed = 36.0;
        run.update_spawning(FIXED_STEP);
        assert_eq!(run.phase, RunPhase::BossEntering);

        run.phase = RunPhase::Boss;
        run.update_boss(FIXED_STEP);
        let boss = run.boss.expect("boss spawns when combat starts");
        run.boss = Some(Boss { hp: 1.0, ..boss });
        run.player_bullets.spawn(
            run.boss.as_ref().unwrap().x,
            run.boss.as_ref().unwrap().y,
            0.0,
            0.0,
            20.0,
            500.0,
            Color::WHITE,
            BulletKind::Heavy,
            3.0,
            0.0,
            0.0,
        );
        run.resolve_player_bullets();
        assert_eq!(run.phase, RunPhase::Cleared);
    }

    #[test]
    fn stronger_orbs_cost_more_sp_and_charge_more_slowly() {
        assert!(Orb::AzureRose.sp_rate() > Orb::ChronoGear.sp_rate());
        assert!(Orb::ChronoGear.sp_rate() > Orb::MirrorPrism.sp_rate());
        assert!(Orb::MirrorPrism.sp_rate() > Orb::CrimsonCrown.sp_rate());
        assert!(Orb::AzureRose.sp_cost() < Orb::CrimsonCrown.sp_cost());
    }

    #[test]
    fn player_stays_inside_the_play_field() {
        let mut run = fresh_run(0);
        let mut input = InputState::default();
        input.left = true;
        for _ in 0..300 {
            run.update_player(&mut input, FIXED_STEP);
        }
        assert!(run.player.x >= 24.0);
        input.left = false;
        input.right = true;
        for _ in 0..300 {
            run.update_player(&mut input, FIXED_STEP);
        }
        assert!(run.player.x <= GAME_WIDTH - 24.0);
    }

    #[test]
    fn enemy_bullets_hit_the_player_once_per_invulnerability_window() {
        let mut run = fresh_run(0);
        run.enemy_bullets.spawn(
            run.player.x,
            run.player.y,
            0.0,
            0.0,
            8.0,
            10.0,
            Color::WHITE,
            BulletKind::BossOrb,
            5.0,
            0.0,
            0.0,
        );
        run.resolve_enemy_bullets();
        assert!((run.player.hp - 90.0).abs() < 0.001);
        run.enemy_bullets.spawn(
            run.player.x,
            run.player.y,
            0.0,
            0.0,
            8.0,
            10.0,
            Color::WHITE,
            BulletKind::BossOrb,
            5.0,
            0.0,
            0.0,
        );
        run.resolve_enemy_bullets();
        assert!((run.player.hp - 90.0).abs() < 0.001);
    }

    #[test]
    fn safe_lane_interval_is_continuous_and_cut_in_is_reachable() {
        assert!(hits_safe_lane(270.0, 0.0, 0.0, 220.0, 7.0, 10.0, 270.0));
        assert!(!hits_safe_lane(100.0, 0.0, 0.0, 220.0, 7.0, 10.0, 400.0));
        assert!(hits_safe_lane(0.0, 500.0, 300.0, 0.0, 7.0, 10.0, 270.0));
        assert!(!hits_safe_lane(270.0, 150.0, 0.0, -200.0, 7.0, 10.0, 270.0));
        assert!(hits_safe_lane(270.0, 820.0, 0.0, 0.0, 7.0, 10.0, 270.0));
        let furthest_distance = GAME_WIDTH - 48.0;
        assert!(furthest_distance / 270.0 < CUT_IN_DURATION);
    }

    #[test]
    fn every_spell_preserves_its_safe_lane_at_60_hz() {
        for (spell_index, spell) in SpellKind::ALL.into_iter().enumerate() {
            let mut run = fresh_run(4);
            run.phase = RunPhase::Boss;
            let mut boss = run.make_boss(4);
            boss.safe_lane_x = [86.0, 270.0, 454.0][spell_index % 3];
            boss.enraged = spell_index % 2 == 1;
            run.player.x = boss.safe_lane_x;
            run.player.y = 820.0;
            let starting_hp = run.player.hp;
            let mut emitted = false;
            for step in 0..720 {
                if step % 10 == 0 {
                    boss.spell_segment = (step / 90) % 6;
                    run.fire_spell_pattern(&mut boss, spell);
                    boss.volley = boss.volley.wrapping_add(1);
                    emitted |= run.enemy_bullets.count() > 0;
                    for index in 0..run.enemy_bullets.len() {
                        if run.enemy_bullets.active[index] {
                            assert!(
                                !hits_safe_lane(
                                    run.enemy_bullets.x[index],
                                    run.enemy_bullets.y[index],
                                    run.enemy_bullets.vx[index],
                                    run.enemy_bullets.vy[index],
                                    run.enemy_bullets.radius[index],
                                    BOSS_BULLET_LIFE,
                                    boss.safe_lane_x,
                                ),
                                "{spell:?} emitted a lane-crossing bullet"
                            );
                        }
                    }
                }
                run.update_enemy_bullets(FIXED_STEP);
                run.resolve_enemy_bullets();
                assert_eq!(run.player.hp, starting_hp, "{spell:?} hit the safe lane");
            }
            assert!(emitted, "{spell:?} was completely suppressed");
        }
    }

    #[test]
    fn boss_enters_before_dialogue_and_ambush_is_telegraphed() {
        let mut run = fresh_run(0);
        run.wave_elapsed = 36.0;
        run.update_spawning(FIXED_STEP);
        assert_eq!(run.phase, RunPhase::BossEntering);
        for _ in 0..120 {
            run.update_boss(FIXED_STEP);
            if run.phase == RunPhase::BossDialogue {
                break;
            }
        }
        assert_eq!(run.phase, RunPhase::BossDialogue);
        assert!((run.boss.unwrap().y - 155.0).abs() < 0.01);
        for _ in 0..3 {
            run.update_boss(FIXED_STEP);
        }
        let boss = run.boss.expect("boss remains visible for dialogue");
        assert!((145.0..=165.0).contains(&boss.y));

        let old_x = run.player.x;
        let mut input = InputState {
            right: true,
            ..InputState::default()
        };
        run.update_player(&mut input, 0.25);
        assert!(run.player.x > old_x);

        let boss = run.boss.unwrap();
        run.player_bullets.spawn(
            boss.x,
            boss.y,
            0.0,
            0.0,
            12.0,
            500.0,
            Color::WHITE,
            BulletKind::Heavy,
            3.0,
            0.0,
            0.0,
        );
        run.resolve_player_bullets();
        assert_eq!(
            run.boss.unwrap().hp,
            boss.hp,
            "dialogue boss must be invulnerable"
        );
        assert!(run.dialogue_anger_timer > 0.0);
        run.telegraph = None;
        run.dialogue_anger_timer = 0.0;
        run.dialogue_anger_cooldown = 0.0;
        run.dialogue_anger_count = 0;

        run.player.invulnerable = 600;
        assert!(
            run.telegraph.is_none(),
            "dialogue has no unrelated timer attack"
        );
        run.trigger_dialogue_ambush();
        assert!(
            run.telegraph.is_some(),
            "ambush starts with a visible warning"
        );
        for _ in 0..42 {
            run.update_boss(FIXED_STEP);
        }
        assert!(run.telegraph.is_none());
        assert!(run.enemy_bullets.count() >= 3);
    }

    #[test]
    fn mob_volleys_are_small_and_aimed_at_the_player() {
        for kind in [
            EnemyKind::TeaFairy,
            EnemyKind::CardSoldier,
            EnemyKind::ClockRabbit,
            EnemyKind::CheshireWitch,
            EnemyKind::MirrorDoll,
        ] {
            let mut run = fresh_run(0);
            run.spawn_enemy(kind, 270.0, 90.0);
            run.enemies[0].fire_timer = 0.0;
            run.update_enemies(FIXED_STEP);
            let enemy = run.enemies[0];
            let aim = (run.player.y - enemy.y).atan2(run.player.x - enemy.x);
            assert!((1..=3).contains(&run.enemy_bullets.count()), "{kind:?}");
            for index in 0..run.enemy_bullets.len() {
                if run.enemy_bullets.active[index] {
                    let angle = run.enemy_bullets.vy[index].atan2(run.enemy_bullets.vx[index]);
                    let error = (angle - aim + PI).rem_euclid(TAU) - PI;
                    assert!(error.abs() <= 0.101, "{kind:?} was not an aimed shot");
                }
            }
        }
    }

    #[test]
    fn ideal_fire_can_clear_each_wave_without_overcrowding() {
        for stage in 0..STAGES.len() {
            let mut run = fresh_run(stage);
            let mut input = InputState {
                fire: true,
                ..InputState::default()
            };
            let mut max_active = 0;
            for _ in 0..(60 * 60) {
                if run.phase != RunPhase::Waves {
                    break;
                }
                if let Some(enemy) = run.enemies.iter().find(|enemy| enemy.active) {
                    run.player.x = enemy.x.clamp(24.0, GAME_WIDTH - 24.0);
                }
                run.player.invulnerable = 60_000;
                run.update(&mut input, FIXED_STEP);
                let active = run.enemies.iter().filter(|enemy| enemy.active).count();
                max_active = max_active.max(active);
                assert!(active <= if stage >= 3 { 4 } else { 3 });
            }
            assert_eq!(run.phase, RunPhase::BossEntering, "stage {stage}");
            assert!(run.score > 0, "stage {stage} had no killable enemies");
            assert!(max_active > 0);
        }
    }

    #[test]
    fn shot_hold_auto_advances_but_pointer_fire_does_not() {
        let mut run = fresh_run(0);
        run.phase = RunPhase::BossDialogue;
        run.boss = Some(run.make_boss(0));
        run.player.fire_cooldown = 999.0;
        let mut input = InputState {
            fire: true,
            ..InputState::default()
        };
        for _ in 0..40 {
            run.update(&mut input, FIXED_STEP);
        }
        assert!(run.dialogue_auto_advance);

        let mut run = fresh_run(0);
        run.phase = RunPhase::BossDialogue;
        run.boss = Some(run.make_boss(0));
        run.player.fire_cooldown = 999.0;
        let mut input = InputState {
            pointer_fire: true,
            ..InputState::default()
        };
        for _ in 0..40 {
            run.update(&mut input, FIXED_STEP);
        }
        assert!(!run.dialogue_auto_advance);
    }

    #[test]
    fn hitting_dialogue_boss_triggers_cooldown_limited_counterattack() {
        let mut run = fresh_run(0);
        run.phase = RunPhase::BossDialogue;
        run.boss = Some(run.make_boss(0));
        let hp = run.boss.unwrap().hp;
        for _ in 0..2 {
            let boss = run.boss.unwrap();
            run.player_bullets.spawn(
                boss.x,
                boss.y,
                0.0,
                0.0,
                12.0,
                500.0,
                Color::WHITE,
                BulletKind::Heavy,
                3.0,
                0.0,
                0.0,
            );
            run.resolve_player_bullets();
        }
        assert_eq!(run.boss.unwrap().hp, hp);
        assert_eq!(run.dialogue_anger_count, 1);
        assert!(run.dialogue_anger_timer > 0.0);
        assert_eq!(
            run.telegraph.unwrap().source,
            TelegraphSource::PlayerHitCounter
        );
        for _ in 0..42 {
            run.update_boss(FIXED_STEP);
        }
        assert!(run.telegraph.is_none());
        assert!(run.enemy_bullets.count() >= 5);
        for _ in 0..40 {
            run.update_boss(FIXED_STEP);
        }
        assert_eq!(run.dialogue_anger_timer, 0.0);
    }

    #[test]
    fn player_spell_is_deterministic_and_lasts_84_ticks() {
        let mut first = fresh_run(4);
        let mut second = fresh_run(4);
        first.player.sp = first.player.max_sp;
        second.player.sp = second.player.max_sp;
        first.cast_special();
        second.cast_special();
        let mut input = InputState::default();
        for _ in 0..84 {
            first.update_player(&mut input, FIXED_STEP);
            second.update_player(&mut input, FIXED_STEP);
        }
        assert!(first.player.active_spell.is_none());
        assert!(second.player.active_spell.is_none());
        assert_eq!(first.player_bullets.count(), second.player_bullets.count());
        for index in 0..first.player_bullets.len() {
            assert_eq!(
                first.player_bullets.active[index],
                second.player_bullets.active[index]
            );
            assert_eq!(
                first.player_bullets.x[index],
                second.player_bullets.x[index]
            );
            assert_eq!(
                first.player_bullets.y[index],
                second.player_bullets.y[index]
            );
            assert_eq!(
                first.player_bullets.angle[index],
                second.player_bullets.angle[index]
            );
            assert_eq!(
                first.player_bullets.kind[index],
                second.player_bullets.kind[index]
            );
        }
        assert!(first.player_bullets.count() >= 100);
    }

    #[test]
    fn enemy_variants_change_stats_without_adding_radial_attacks() {
        let mut run = fresh_run(0);
        run.spawn_index = 0;
        run.spawn_enemy(EnemyKind::TeaFairy, 100.0, 100.0);
        run.spawn_index = 1;
        run.spawn_enemy(EnemyKind::TeaFairy, 200.0, 100.0);
        run.spawn_index = 2;
        run.spawn_enemy(EnemyKind::TeaFairy, 300.0, 100.0);
        let swift = run.enemies[0];
        let armored = run.enemies[1];
        let normal = run.enemies[2];
        assert_eq!(swift.variant, EnemyVariant::Swift);
        assert_eq!(armored.variant, EnemyVariant::Armored);
        assert_eq!(normal.variant, EnemyVariant::Normal);
        assert!(swift.hp < normal.hp);
        assert!(armored.hp > normal.hp);
        assert!(swift.radius < normal.radius);
        assert!(armored.radius > normal.radius);
        run.enemies[0].fire_timer = 0.0;
        run.update_enemies(FIXED_STEP);
        assert!(run.enemy_bullets.count() <= 2);
    }
}
