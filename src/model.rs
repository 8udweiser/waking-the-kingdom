use rune::Color;
use serde::{Deserialize, Serialize};

pub const GAME_WIDTH: f32 = 540.0;
pub const GAME_HEIGHT: f32 = 960.0;
pub const FIXED_STEP: f32 = 1.0 / 60.0;
pub const MAX_ENEMY_BULLETS: usize = 4096;
pub const MAX_PLAYER_BULLETS: usize = 512;
pub const MAX_ENEMIES: usize = 96;
pub const MAX_ITEMS: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Japanese,
    English,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Boss,
    Alice,
}

#[derive(Clone, Copy, Debug)]
pub struct DialogueLine {
    pub speaker: Speaker,
    pub japanese: &'static str,
    pub english: &'static str,
    pub triggers_ambush: bool,
}

impl DialogueLine {
    pub fn text(self, language: Language) -> &'static str {
        match language {
            Language::Japanese => self.japanese,
            Language::English => self.english,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Story,
    StageSelect,
    Shop,
    Controls,
    Dialogue,
    Playing,
    Results,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Waves,
    BossEntering,
    BossDialogue,
    Boss,
    Cleared,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orb {
    AzureRose,
    ChronoGear,
    MirrorPrism,
    CrimsonCrown,
}

impl Orb {
    pub const ALL: [Orb; 4] = [
        Orb::AzureRose,
        Orb::ChronoGear,
        Orb::MirrorPrism,
        Orb::CrimsonCrown,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Orb::AzureRose => "Azure Rose",
            Orb::ChronoGear => "Chrono Gear",
            Orb::MirrorPrism => "Mirror Prism",
            Orb::CrimsonCrown => "Crimson Crown",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Orb::AzureRose => "Rose",
            Orb::ChronoGear => "Gear",
            Orb::MirrorPrism => "Prism",
            Orb::CrimsonCrown => "Crown",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Orb::AzureRose => "Balanced petals. Fast SP charge.",
            Orb::ChronoGear => "Aimed clock shots. Steady charge.",
            Orb::MirrorPrism => "Needle-like focused fire. Slow charge.",
            Orb::CrimsonCrown => "Heavy royal fire. Very slow charge.",
        }
    }

    pub fn cost(self) -> u64 {
        match self {
            Orb::AzureRose => 1200,
            Orb::ChronoGear => 1800,
            Orb::MirrorPrism => 2600,
            Orb::CrimsonCrown => 3600,
        }
    }

    pub fn sp_cost(self) -> f32 {
        match self {
            Orb::AzureRose => 100.0,
            Orb::ChronoGear => 140.0,
            Orb::MirrorPrism => 190.0,
            Orb::CrimsonCrown => 250.0,
        }
    }

    pub fn sp_rate(self) -> f32 {
        match self {
            Orb::AzureRose => 8.0,
            Orb::ChronoGear => 6.5,
            Orb::MirrorPrism => 5.0,
            Orb::CrimsonCrown => 3.8,
        }
    }

    pub fn image(self) -> &'static str {
        match self {
            Orb::AzureRose => "orb_azure_rose.png",
            Orb::ChronoGear => "orb_chrono_gear.png",
            Orb::MirrorPrism => "orb_mirror_prism.png",
            Orb::CrimsonCrown => "orb_crimson_crown.png",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnemyVariant {
    #[default]
    Normal,
    Swift,
    Armored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnemyKind {
    TeaFairy,
    CardSoldier,
    ClockRabbit,
    CheshireWitch,
    MirrorDoll,
}

impl EnemyKind {
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::TeaFairy => "Tea Fairy",
            EnemyKind::CardSoldier => "Card Soldier",
            EnemyKind::ClockRabbit => "Clock Rabbit",
            EnemyKind::CheshireWitch => "Cheshire Witch",
            EnemyKind::MirrorDoll => "Mirror Doll",
        }
    }

    pub fn image(self) -> &'static str {
        match self {
            EnemyKind::TeaFairy => "enemy_tea_fairy.png",
            EnemyKind::CardSoldier => "enemy_card_soldier.png",
            EnemyKind::ClockRabbit => "enemy_clock_rabbit.png",
            EnemyKind::CheshireWitch => "enemy_cheshire_witch.png",
            EnemyKind::MirrorDoll => "enemy_mirror_doll.png",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    Orb,
    Needle,
    Card,
    Heavy,
    BossOrb,
    BossCard,
    BossNeedle,
    BossPetal,
    BossStar,
    BossWave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossMode {
    Normal,
    CutIn,
    Spell,
    FinisherLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellKind {
    TeaWaltzRing,
    SugarCrossSpiral,
    ClockworkPendulum,
    TwelveHourNeedle,
    MirrorCorridor,
    CheshireCrescent,
    CrimsonCurtain,
    RoyalGuillotine,
    AbyssKaleidoscope,
    ZeroRulebookStorm,
}

impl SpellKind {
    pub const ALL: [SpellKind; 10] = [
        SpellKind::TeaWaltzRing,
        SpellKind::SugarCrossSpiral,
        SpellKind::ClockworkPendulum,
        SpellKind::TwelveHourNeedle,
        SpellKind::MirrorCorridor,
        SpellKind::CheshireCrescent,
        SpellKind::CrimsonCurtain,
        SpellKind::RoyalGuillotine,
        SpellKind::AbyssKaleidoscope,
        SpellKind::ZeroRulebookStorm,
    ];
}

pub fn spell_for_slot(stage: usize, slot: usize) -> SpellKind {
    const BOSS_SPELLS: [[SpellKind; 2]; 4] = [
        [SpellKind::TeaWaltzRing, SpellKind::SugarCrossSpiral],
        [SpellKind::ClockworkPendulum, SpellKind::TwelveHourNeedle],
        [SpellKind::MirrorCorridor, SpellKind::CheshireCrescent],
        [SpellKind::CrimsonCurtain, SpellKind::RoyalGuillotine],
    ];
    if stage < 4 {
        BOSS_SPELLS[stage][slot % 2]
    } else {
        const FINAL_SEQUENCE: [SpellKind; 4] = [
            SpellKind::AbyssKaleidoscope,
            SpellKind::ZeroRulebookStorm,
            SpellKind::MirrorCorridor,
            SpellKind::RoyalGuillotine,
        ];
        FINAL_SEQUENCE[slot % FINAL_SEQUENCE.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelegraphSource {
    ScenarioAmbush,
    PlayerHitCounter,
}

#[derive(Clone, Copy, Debug)]
pub struct Telegraph {
    pub source: TelegraphSource,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub timer: f32,
    pub duration: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bullet {
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub damage: f32,
    pub color: Color,
    pub kind: BulletKind,
    pub angle: f32,
    pub spin: f32,
    pub age: f32,
    pub life: f32,
    pub homing: f32,
}

impl Default for Bullet {
    fn default() -> Self {
        Self {
            active: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            radius: 5.0,
            damage: 8.0,
            color: Color::WHITE,
            kind: BulletKind::Orb,
            angle: 0.0,
            spin: 0.0,
            age: 0.0,
            life: 8.0,
            homing: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerSpellState {
    pub orb: Orb,
    pub ticks_elapsed: u16,
    pub total_ticks: u16,
    pub base_aim: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub power: u32,
    pub sp: f32,
    pub max_sp: f32,
    pub invulnerable: u32,
    pub focused: bool,
    pub fire_cooldown: f32,
    pub spell_cooldown: f32,
    pub active_spell: Option<PlayerSpellState>,
    pub move_touch: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            x: GAME_WIDTH * 0.5,
            y: GAME_HEIGHT - 120.0,
            target_x: GAME_WIDTH * 0.5,
            target_y: GAME_HEIGHT - 120.0,
            hp: 100.0,
            max_hp: 200.0,
            power: 1,
            sp: 100.0,
            max_sp: 400.0,
            invulnerable: 0,
            focused: false,
            fire_cooldown: 0.0,
            spell_cooldown: 0.0,
            active_spell: None,
            move_touch: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    pub active: bool,
    pub kind: EnemyKind,
    pub variant: EnemyVariant,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub age: f32,
    pub fire_timer: f32,
    pub pattern_timer: f32,
    pub phase: u8,
    pub is_card: bool,
    pub card_angle: f32,
    pub hit_flash: u32,
}

impl Default for Enemy {
    fn default() -> Self {
        Self {
            active: false,
            kind: EnemyKind::TeaFairy,
            variant: EnemyVariant::Normal,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            hp: 1.0,
            max_hp: 1.0,
            radius: 24.0,
            age: 0.0,
            fire_timer: 0.0,
            pattern_timer: 0.0,
            phase: 0,
            is_card: false,
            card_angle: 0.0,
            hit_flash: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Heal,
    Power,
    Sp,
    OrbAzureRose,
    OrbChronoGear,
    OrbMirrorPrism,
    OrbCrimsonCrown,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub active: bool,
    pub kind: ItemKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            active: false,
            kind: ItemKind::Heal,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Boss {
    pub kind: usize,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub age: f32,
    pub fire_timer: f32,
    pub hit_flash: u32,
    pub enraged: bool,
    pub mode: BossMode,
    pub mode_timer: f32,
    pub spell_index: usize,
    pub spell_segment: usize,
    pub segment_timer: f32,
    pub safe_lane_x: f32,
    pub volley: u32,
    /// Countdown to the next lane-ignoring aimed volley (anti-camping).
    pub hunt_timer: f32,
}

impl Default for Boss {
    fn default() -> Self {
        Self {
            kind: 0,
            x: GAME_WIDTH * 0.5,
            y: 150.0,
            hp: 1.0,
            max_hp: 1.0,
            radius: 54.0,
            age: 0.0,
            fire_timer: 0.0,
            hit_flash: 0,
            enraged: false,
            mode: BossMode::Normal,
            mode_timer: 0.0,
            spell_index: 0,
            spell_segment: 0,
            segment_timer: 0.0,
            safe_lane_x: GAME_WIDTH * 0.5,
            volley: 0,
            hunt_timer: 2.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fire: bool,
    pub focus: bool,
    pub special: bool,
    pub special_requested: bool,
    /// false while the special key/button is held, so holding it does not re-trigger.
    pub special_armed: bool,
    pub pointer_fire: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            left: false,
            right: false,
            up: false,
            down: false,
            fire: false,
            focus: false,
            special: false,
            special_requested: false,
            special_armed: true,
            pointer_fire: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveData {
    #[serde(default)]
    pub language: Language,
    pub unlocked_stage: usize,
    pub cleared_stages: Vec<bool>,
    pub best_scores: Vec<u64>,
    pub score: u64,
    pub owned_orbs: Vec<Orb>,
    pub equipped_orb: Orb,
    pub story_seen: bool,
    pub healing_stock: u32,
    pub power_stock: u32,
    pub sp_stock: u32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            language: Language::Japanese,
            unlocked_stage: 0,
            cleared_stages: vec![false; 5],
            best_scores: vec![0; 5],
            score: 0,
            owned_orbs: vec![Orb::AzureRose],
            equipped_orb: Orb::AzureRose,
            story_seen: false,
            healing_stock: 0,
            power_stock: 0,
            sp_stock: 0,
        }
    }
}

pub struct StageDef {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub background: &'static str,
    pub boss_name: &'static str,
    pub boss_image: &'static str,
    pub enemy: EnemyKind,
    pub dialogue: &'static [&'static str],
    pub boss_bgm: &'static str,
}

pub const STAGES: [StageDef; 5] = [
    StageDef {
        title: "Tea Garden",
        subtitle: "Where the afternoon clock refuses to stop",
        background: "bg_tea_garden.png",
        boss_name: "Luna, the Hatter Lady",
        boss_image: "boss_luna.png",
        enemy: EnemyKind::TeaFairy,
        dialogue: &[
            "Welcome, little dreamer. Tea is ready... and so is the game.",
            "Stay for just one more chime. The cards are already shuffling.",
            "No? Then watch closely how a kingdom learns to dance.",
        ],
        boss_bgm: "boss_luna",
    },
    StageDef {
        title: "Card Clockwork",
        subtitle: "A midnight deck running on clockwork",
        background: "bg_card_clockwork.png",
        boss_name: "Chronoa, the Clockkeeper",
        boss_image: "boss_chronoa.png",
        enemy: EnemyKind::CardSoldier,
        dialogue: &[
            "Tick. Your courage is twelve seconds early.",
            "Every soldier becomes a card. Every card becomes a deadline.",
            "Your staff is louder than my clock. For now.",
        ],
        boss_bgm: "boss_chronoa",
    },
    StageDef {
        title: "Mirror Library",
        subtitle: "Every reflection keeps a different secret",
        background: "bg_mirror_library.png",
        boss_name: "Chatnoir, the Cheshire Duchess",
        boss_image: "boss_chatnoir.png",
        enemy: EnemyKind::MirrorDoll,
        dialogue: &[
            "Smile, heroine. The library rewards a pretty reflection.",
            "I borrowed tomorrow's hour. Do try to keep up.",
            "A mirror cannot blink first. Can you?",
        ],
        boss_bgm: "boss_chatnoir",
    },
    StageDef {
        title: "Queen Palace",
        subtitle: "A royal order written in falling cards",
        background: "bg_queen_palace.png",
        boss_name: "Rouge, the Queen of Hearts",
        boss_image: "boss_rouge.png",
        enemy: EnemyKind::CheshireWitch,
        dialogue: &[
            "Off with your doubts! Off with your doubts!",
            "The court has judged your spellwork... harshly.",
            "Then let the whole palace see your final card.",
        ],
        boss_bgm: "boss_rouge",
    },
    StageDef {
        title: "Wonderland Abyss",
        subtitle: "Beyond the looking glass, the rulebook ends",
        background: "bg_wonderland_abyss.png",
        boss_name: "Alice Zero",
        boss_image: "boss_alice_zero.png",
        enemy: EnemyKind::ClockRabbit,
        dialogue: &[
            "You reached the place where every ending was stored.",
            "I am the zero after the story ends. You are the error.",
            "No kingdom, no queen, no spell. Only us.",
        ],
        boss_bgm: "boss_alice_zero",
    },
];

pub const STORY_PAGES: [&str; 4] = [
    "The kingdom fell asleep beneath a silver bell. When Alice opened its clock, every spell became a card and every card became a promise.",
    "With a blue sailor coat, a red ribbon, and her mother's star-tipped staff, Alice crossed the tea garden to wake the royal court before midnight.",
    "Four strange ladies guard the kingdom's hours. Beyond them waits the Abyss, where the forgotten Alice Zero turns every cleared stage into a final duel.",
    "Use healing drops, trade score for power, and bind a magic orb to your staff. The trump-card storm is your strongest spell -- if you can charge it in time.",
];
