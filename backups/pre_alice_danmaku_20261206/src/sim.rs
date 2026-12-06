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
            orb,
            pending_items: Vec::new(),
            pending_sfx: Vec::new(),
        }
    }

    pub fn update(&mut self, input: &InputState, dt: f32) {
        if !matches!(self.phase, RunPhase::Waves | RunPhase::Boss) {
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
    }

    fn update_player(&mut self, input: &InputState, dt: f32) {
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
        if input.special && self.player.spell_cooldown <= 0.0 {
            self.cast_special();
        }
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

    fn cast_special(&mut self) {
        if self.player.sp < self.orb.sp_cost() {
            return;
        }
        self.player.sp -= self.orb.sp_cost();
        self.player.spell_cooldown = 0.65;
        self.spell_flash = 1.0;
        self.shake = 0.7;
        self.pending_sfx.push("spell_trump");
        let x = self.player.x;
        let y = self.player.y - 28.0;
        match self.orb {
            Orb::AzureRose => {
                for index in 0..24 {
                    let angle = index as f32 * TAU / 24.0;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        390.0,
                        8.0,
                        28.0,
                        oklch(0.83, 0.17, 335.0),
                        BulletKind::Card,
                        5.0,
                        7.0,
                        0.0,
                    );
                }
            }
            Orb::ChronoGear => {
                for index in 0..36 {
                    let angle = index as f32 * TAU / 36.0 + self.elapsed * 2.2;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        440.0,
                        6.0,
                        24.0,
                        oklch(0.86, 0.15, 78.0),
                        BulletKind::Needle,
                        4.5,
                        12.0,
                        0.0,
                    );
                }
            }
            Orb::MirrorPrism => {
                let aim = self.aim_angle();
                for side in [-1.0f32, 1.0] {
                    for index in 0..5 {
                        self.player_bullets.spawn(
                            x,
                            y,
                            aim + side * (index as f32 * 0.055),
                            820.0,
                            4.0,
                            34.0,
                            oklch(0.93, 0.12, 205.0),
                            BulletKind::Needle,
                            4.0,
                            16.0,
                            0.0,
                        );
                    }
                }
                for index in 0..16 {
                    self.player_bullets.spawn(
                        x,
                        y,
                        index as f32 * TAU / 16.0,
                        330.0,
                        7.0,
                        26.0,
                        oklch(0.86, 0.14, 225.0),
                        BulletKind::Orb,
                        5.0,
                        5.0,
                        0.0,
                    );
                }
            }
            Orb::CrimsonCrown => {
                for index in 0..48 {
                    let angle = index as f32 * TAU / 48.0 + self.elapsed;
                    self.player_bullets.spawn(
                        x,
                        y,
                        angle,
                        430.0,
                        9.0,
                        32.0,
                        oklch(0.75, 0.2, 20.0),
                        BulletKind::Card,
                        5.0,
                        10.0,
                        0.0,
                    );
                }
                let aim = self.aim_angle();
                for offset in [-0.18f32, -0.09, 0.0, 0.09, 0.18] {
                    self.player_bullets.spawn(
                        x,
                        y,
                        aim + offset,
                        610.0,
                        8.0,
                        40.0,
                        oklch(0.9, 0.16, 35.0),
                        BulletKind::Heavy,
                        4.0,
                        4.0,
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
        let wave_limit = 18.0 + self.stage as f32 * 2.0;
        if self.wave_elapsed >= wave_limit {
            self.phase = RunPhase::BossDialogue;
            self.dialogue_index = 0;
            self.enemy_bullets.clear();
            self.player_bullets.clear();
            return;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer > 0.0 {
            return;
        }
        self.spawn_timer = (0.88 - self.stage as f32 * 0.055).max(0.42);
        let kind = STAGES[self.stage.min(STAGES.len() - 1)].enemy;
        let count = if self.stage >= 3 && self.spawn_index % 3 == 0 {
            2
        } else {
            1
        };
        for offset in 0..count {
            let index = self.spawn_index as usize + offset;
            let unit = pseudo_random(index as u32 + self.stage as u32 * 97);
            let x = 55.0 + unit * 430.0;
            self.spawn_enemy(kind, x, -55.0 - offset as f32 * 45.0);
        }
        self.spawn_index += count as u32;
    }

    fn spawn_enemy(&mut self, kind: EnemyKind, x: f32, y: f32) {
        let Some(enemy) = self.enemies.iter_mut().find(|enemy| !enemy.active) else {
            return;
        };
        let stage_hp = 1.0 + self.stage as f32 * 0.65;
        enemy.active = true;
        enemy.kind = kind;
        enemy.x = x;
        enemy.y = y;
        enemy.vx = x;
        enemy.vy = 45.0 + self.stage as f32 * 4.0;
        enemy.hp = match kind {
            EnemyKind::TeaFairy => 42.0 * stage_hp,
            EnemyKind::CardSoldier => 64.0 * stage_hp,
            EnemyKind::ClockRabbit => 58.0 * stage_hp,
            EnemyKind::CheshireWitch => 72.0 * stage_hp,
            EnemyKind::MirrorDoll => 78.0 * stage_hp,
        };
        enemy.max_hp = enemy.hp;
        enemy.radius = match kind {
            EnemyKind::TeaFairy => 23.0,
            EnemyKind::CardSoldier => 27.0,
            EnemyKind::ClockRabbit => 26.0,
            EnemyKind::CheshireWitch => 29.0,
            EnemyKind::MirrorDoll => 30.0,
        };
        enemy.age = 0.0;
        enemy.fire_timer = 0.7 + pseudo_random(index_seed(self.spawn_index)) * 0.8;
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
            let aim = (self.player.y - enemy.y).atan2(self.player.x - enemy.x);
            match enemy.kind {
                EnemyKind::TeaFairy => {
                    enemy.x = enemy.vx + (enemy.age * 2.1).sin() * 105.0;
                    enemy.y += enemy.vy * dt;
                    if enemy.fire_timer <= 0.0 {
                        enemy.fire_timer = 1.35;
                        for offset in [-0.18f32, 0.0, 0.18] {
                            self.spawn_enemy_bullet(
                                enemy.x,
                                enemy.y + 18.0,
                                aim + offset,
                                210.0,
                                7.0,
                                8.0,
                                oklch(0.82, 0.13, 155.0),
                                BulletKind::Orb,
                            );
                        }
                    }
                }
                EnemyKind::CardSoldier => {
                    if !enemy.is_card {
                        if enemy.y < 145.0 {
                            enemy.y += enemy.vy * dt;
                        }
                        if enemy.fire_timer <= 0.0 {
                            enemy.fire_timer = 1.5;
                            self.spawn_enemy_bullet(
                                enemy.x,
                                enemy.y + 10.0,
                                aim,
                                240.0,
                                6.0,
                                9.0,
                                oklch(0.78, 0.16, 45.0),
                                BulletKind::Card,
                            );
                        }
                        if enemy.age > 2.4 && enemy.y >= 140.0 {
                            enemy.is_card = true;
                            let dx = self.player.x - enemy.x;
                            let dy = self.player.y - enemy.y;
                            let length = (dx * dx + dy * dy).sqrt().max(1.0);
                            enemy.vx = dx / length * 430.0;
                            enemy.vy = dy / length * 430.0;
                            enemy.card_angle = dy.atan2(dx);
                        }
                    } else {
                        enemy.x += enemy.vx * dt;
                        enemy.y += enemy.vy * dt;
                        enemy.card_angle = enemy.vy.atan2(enemy.vx);
                    }
                }
                EnemyKind::ClockRabbit => {
                    let chase = (self.player.x - enemy.x) * 0.65;
                    enemy.vx = (enemy.age * 4.2).sin() * 95.0 + chase;
                    enemy.x += enemy.vx * dt;
                    enemy.y += enemy.vy * dt;
                    if enemy.fire_timer <= 0.0 {
                        enemy.fire_timer = 1.55;
                        for shot in 0..8 {
                            self.spawn_enemy_bullet(
                                enemy.x,
                                enemy.y,
                                shot as f32 * TAU / 8.0 + enemy.age,
                                185.0,
                                6.0,
                                9.0,
                                oklch(0.88, 0.13, 82.0),
                                BulletKind::BossOrb,
                            );
                        }
                    }
                }
                EnemyKind::CheshireWitch => {
                    enemy.x = GAME_WIDTH * 0.5 + (enemy.age * 1.55).sin() * 190.0;
                    enemy.y += 32.0 * dt;
                    if enemy.pattern_timer > 3.1 {
                        enemy.pattern_timer = 0.0;
                        enemy.x = 70.0
                            + pseudo_random(index_seed(self.spawn_index) + enemy.age as u32)
                                * 400.0;
                        enemy.y = 105.0 + pseudo_random(index_seed(self.spawn_index) + 7) * 100.0;
                    }
                    if enemy.fire_timer <= 0.0 {
                        enemy.fire_timer = 0.95;
                        for shot in 0..4 {
                            self.spawn_enemy_bullet(
                                enemy.x,
                                enemy.y,
                                aim + shot as f32 * TAU / 4.0 + enemy.age * 2.0,
                                195.0,
                                7.0,
                                10.0,
                                oklch(0.78, 0.17, 305.0),
                                BulletKind::BossOrb,
                            );
                        }
                    }
                }
                EnemyKind::MirrorDoll => {
                    enemy.x = GAME_WIDTH * 0.5 + (enemy.age * 1.2).sin() * 150.0;
                    enemy.y = 170.0 + (enemy.age * 1.9).sin() * 92.0;
                    if enemy.fire_timer <= 0.0 {
                        enemy.fire_timer = 1.25;
                        for side in [-1.0f32, 1.0] {
                            for shot in 0..4 {
                                self.spawn_enemy_bullet(
                                    enemy.x,
                                    enemy.y + 15.0,
                                    PI / 2.0 + side * 0.12 + shot as f32 * side * 0.035,
                                    260.0,
                                    6.0,
                                    10.0,
                                    oklch(0.88, 0.13, 210.0),
                                    BulletKind::BossNeedle,
                                );
                            }
                        }
                    }
                }
            }
            if enemy.y > GAME_HEIGHT + 80.0 {
                enemy.active = false;
            }
            self.enemies[index] = enemy;
        }
    }

    fn update_boss(&mut self, dt: f32) {
        if self.phase != RunPhase::Boss {
            return;
        }
        if self.boss.is_none() {
            self.boss = Some(self.make_boss(self.stage));
        }
        let Some(mut boss) = self.boss else {
            return;
        };
        boss.age += dt;
        boss.pattern_timer += dt;
        boss.fire_timer -= dt;
        if boss.hit_flash > 0 {
            boss.hit_flash -= 1;
        }
        let rage = if boss.max_hp > 0.0 {
            boss.hp / boss.max_hp < 0.5
        } else {
            false
        };
        boss.enraged = rage;
        let speed = if rage { 2.4 } else { 1.7 };
        boss.x = GAME_WIDTH * 0.5 + (boss.age * speed).sin() * 145.0;
        boss.y = 145.0 + (boss.age * 1.15).sin() * 25.0;
        if boss.pattern_timer > 4.2 {
            boss.pattern_timer = 0.0;
            boss.pattern = (boss.pattern + 1) % 4;
        }
        if boss.fire_timer <= 0.0 {
            self.fire_boss_pattern(&mut boss);
            boss.fire_timer = if rage { 0.42 } else { 0.62 };
        }
        self.boss = Some(boss);
    }

    fn make_boss(&self, stage: usize) -> Boss {
        let max_hp = match stage {
            0 => 1500.0,
            1 => 1950.0,
            2 => 2450.0,
            3 => 3050.0,
            _ => 5000.0,
        };
        Boss {
            kind: stage,
            hp: max_hp,
            max_hp,
            radius: if stage == 4 { 62.0 } else { 54.0 },
            ..Boss::default()
        }
    }

    fn fire_boss_pattern(&mut self, boss: &mut Boss) {
        let aim = (self.player.y - boss.y).atan2(self.player.x - boss.x);
        let rage = boss.enraged;
        match boss.kind {
            0 => {
                let count = if rage { 24 } else { 18 };
                for shot in 0..count {
                    self.spawn_enemy_bullet(
                        boss.x,
                        boss.y,
                        shot as f32 * TAU / count as f32 + boss.age * 0.3,
                        175.0,
                        8.0,
                        10.0,
                        oklch(0.84, 0.14, 155.0),
                        BulletKind::BossOrb,
                    );
                }
                for offset in [-0.22f32, -0.11, 0.0, 0.11, 0.22] {
                    self.spawn_enemy_bullet(
                        boss.x,
                        boss.y + 15.0,
                        aim + offset,
                        260.0,
                        6.0,
                        11.0,
                        oklch(0.9, 0.13, 75.0),
                        BulletKind::BossNeedle,
                    );
                }
            }
            1 => {
                let arms = if rage { 5 } else { 3 };
                for arm in 0..arms {
                    for shot in 0..5 {
                        let angle =
                            boss.age * 1.8 + arm as f32 * TAU / arms as f32 + shot as f32 * 0.08;
                        self.spawn_enemy_bullet(
                            boss.x,
                            boss.y,
                            angle,
                            225.0,
                            6.0,
                            11.0,
                            oklch(0.86, 0.14, 80.0),
                            BulletKind::BossNeedle,
                        );
                    }
                }
            }
            2 => {
                for row in 0..3 {
                    for shot in 0..11 {
                        let angle = 0.28 + shot as f32 * 0.12 + row as f32 * 0.035;
                        self.spawn_enemy_bullet(
                            boss.x - 70.0,
                            boss.y + 20.0,
                            angle,
                            205.0,
                            7.0,
                            12.0,
                            oklch(0.8, 0.16, 305.0),
                            BulletKind::BossOrb,
                        );
                    }
                }
                if rage {
                    for shot in 0..12 {
                        self.spawn_enemy_bullet(
                            boss.x,
                            boss.y,
                            shot as f32 * TAU / 12.0,
                            280.0,
                            5.0,
                            13.0,
                            oklch(0.92, 0.12, 210.0),
                            BulletKind::BossNeedle,
                        );
                    }
                }
            }
            3 => {
                for shot in 0..18 {
                    let angle = aim + (shot as f32 - 8.5) * 0.105;
                    self.spawn_enemy_bullet(
                        boss.x,
                        boss.y + 18.0,
                        angle,
                        205.0,
                        9.0,
                        13.0,
                        oklch(0.75, 0.2, 20.0),
                        BulletKind::BossCard,
                    );
                }
                for column in 0..9 {
                    if column == 4 {
                        continue;
                    }
                    let x = 25.0 + column as f32 * 62.0;
                    self.spawn_enemy_bullet(
                        x,
                        -20.0,
                        PI / 2.0,
                        180.0,
                        7.0,
                        12.0,
                        oklch(0.86, 0.16, 35.0),
                        BulletKind::BossCard,
                    );
                }
            }
            _ => {
                for shot in 0..20 {
                    self.spawn_enemy_bullet(
                        boss.x,
                        boss.y,
                        shot as f32 * TAU / 20.0 - boss.age * 0.8,
                        235.0,
                        7.0,
                        14.0,
                        oklch(0.88, 0.14, 190.0),
                        BulletKind::BossNeedle,
                    );
                }
                for offset in [-0.25f32, -0.12, 0.0, 0.12, 0.25] {
                    self.spawn_enemy_bullet(
                        boss.x,
                        boss.y,
                        aim + offset + boss.age,
                        330.0,
                        8.0,
                        15.0,
                        oklch(0.82, 0.18, 335.0),
                        BulletKind::BossCard,
                    );
                }
                if rage {
                    for column in 0..8 {
                        if column == 3 || column == 4 {
                            continue;
                        }
                        self.spawn_enemy_bullet(
                            35.0 + column as f32 * 67.0,
                            -20.0,
                            PI / 2.0,
                            205.0,
                            7.0,
                            15.0,
                            oklch(0.9, 0.16, 45.0),
                            BulletKind::BossCard,
                        );
                    }
                }
            }
        }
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
                    boss.hp -= damage;
                    boss.hit_flash = 3;
                    if boss.hp <= 0.0 {
                        boss.hp = 0.0;
                        self.add_score(5000 + self.stage as u64 * 1800);
                        self.phase = RunPhase::Cleared;
                        self.enemy_bullets.clear();
                        self.player_bullets.clear();
                        self.maybe_drop_item(boss.x, boss.y + 40.0);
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
            || self.phase != RunPhase::Waves && self.phase != RunPhase::Boss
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

fn kind_spin(kind: BulletKind) -> f32 {
    match kind {
        BulletKind::Card | BulletKind::BossCard => 7.0,
        BulletKind::Needle | BulletKind::BossNeedle => 11.0,
        _ => 3.0,
    }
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
    fn special_spends_sp_and_scatters_cards() {
        let mut run = fresh_run(0);
        run.player.sp = run.player.max_sp;
        run.cast_special();
        assert!(run.player.sp <= run.player.max_sp - Orb::AzureRose.sp_cost() + 0.001);
        assert!(run.player_bullets.count() >= 24);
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
    fn waves_end_in_boss_dialogue_and_boss_fight_clears() {
        let mut run = fresh_run(0);
        run.wave_elapsed = 18.0;
        run.update_spawning(FIXED_STEP);
        assert_eq!(run.phase, RunPhase::BossDialogue);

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
            run.update_player(&input, FIXED_STEP);
        }
        assert!(run.player.x >= 24.0);
        input.left = false;
        input.right = true;
        for _ in 0..300 {
            run.update_player(&input, FIXED_STEP);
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
}
