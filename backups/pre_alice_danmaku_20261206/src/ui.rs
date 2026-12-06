use rune::{
    Color, Cx, Drag, El, KeyEvent, Phase, Shape, SurfaceFit, canvas, col, el, row, text,
    tok::TextStyle,
};

use crate::model::*;
use crate::sim::{BulletPool, Run};
use crate::state::GameState;

const INK: Color = Color::WHITE;
const MUTED: Color = Color {
    r: 0.72,
    g: 0.68,
    b: 0.84,
    a: 1.0,
};
const GOLD: Color = Color {
    r: 1.0,
    g: 0.78,
    b: 0.28,
    a: 1.0,
};
const PANEL: Color = Color {
    r: 0.055,
    g: 0.035,
    b: 0.12,
    a: 0.86,
};
const ROSE: Color = Color {
    r: 0.95,
    g: 0.22,
    b: 0.42,
    a: 1.0,
};
const BLUE: Color = Color {
    r: 0.20,
    g: 0.68,
    b: 1.0,
    a: 1.0,
};

pub fn view(state: &GameState, cx: &mut Cx<GameState>) -> El {
    let (window_width, window_height) = cx.window_size();
    let scale = (window_width / GAME_WIDTH)
        .min(window_height / GAME_HEIGHT)
        .max(0.1);
    let x = (window_width - GAME_WIDTH * scale) * 0.5;
    let y = (window_height - GAME_HEIGHT * scale) * 0.5;
    let content = match state.screen {
        Screen::Title => title_screen(state),
        Screen::Story => story_screen(state),
        Screen::StageSelect => stage_select_screen(state),
        Screen::Shop => shop_screen(state),
        Screen::Controls => controls_screen(state),
        Screen::Dialogue => dialogue_screen(state),
        Screen::Playing => playing_screen(state),
        Screen::Results => results_screen(state),
        Screen::Ending => ending_screen(state),
    };
    el().w_full()
        .h_full()
        .fill(Color {
            r: 0.018,
            g: 0.012,
            b: 0.045,
            a: 1.0,
        })
        .clip_soft(0.0)
        .on_key_up(|state: &mut GameState, event: &KeyEvent, _| state.key_up(event))
        .child(
            el().size(GAME_WIDTH, GAME_HEIGHT)
                .absolute(x, y)
                .scale(scale)
                .origin(0.0, 0.0)
                .clip_soft(0.0)
                .child(content),
        )
}

fn title_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_tea_garden.png"));
    root = root.child(overlay(0.02, 0.01, 0.06, 0.48));
    if let Some(hero) = image_el(state, "hero_alice.png", 315.0, 420.0, 210.0, 430.0) {
        root = root.child(hero);
    }
    root = root.child(
        text("WAKING THE")
            .font(TextStyle::new(30.0, 700.0))
            .color(GOLD)
            .absolute(42.0, 92.0)
            .w(456.0),
    );
    root = root.child(
        text("KINGDOM")
            .font(TextStyle::new(56.0, 800.0))
            .color(INK)
            .absolute(38.0, 132.0)
            .w(464.0),
    );
    root = root.child(
        text("A vertical dream-bullet odyssey")
            .font(TextStyle::new(14.0, 500.0))
            .color(MUTED)
            .absolute(43.0, 210.0)
            .w(454.0),
    );
    root = root.child(
        button("ENTER THE KINGDOM", |state: &mut GameState| {
            state.start_from_title()
        })
        .absolute(105.0, 700.0)
        .w(330.0)
        .h(60.0),
    );
    root = root.child(
        button("HOW TO PLAY", |state: &mut GameState| state.open_controls())
            .absolute(145.0, 775.0)
            .w(250.0)
            .h(48.0)
            .secondary(),
    );
    root = root.child(
        text(format!("SCORE  {}", state.save.score))
            .font(TextStyle::new(13.0, 650.0))
            .color(GOLD)
            .absolute(34.0, 900.0),
    );
    root
}

fn story_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.015, 0.008, 0.045, 0.62));
    root = root.child(
        text("THE KINGDOM IS ASLEEP")
            .font(TextStyle::new(25.0, 750.0))
            .color(GOLD)
            .absolute(38.0, 80.0)
            .w(464.0),
    );
    root = root.child(
        text(STORY_PAGES[state.story_page.min(STORY_PAGES.len() - 1)])
            .font(TextStyle::new(18.0, 450.0))
            .color(INK)
            .absolute(48.0, 300.0)
            .w(444.0)
            .wrap(),
    );
    root = root.child(
        text(format!("{} / {}", state.story_page + 1, STORY_PAGES.len()))
            .font(TextStyle::new(12.0, 600.0))
            .color(MUTED)
            .absolute(235.0, 585.0),
    );
    root = root.child(
        button(
            if state.story_page + 1 == STORY_PAGES.len() {
                "BEGIN"
            } else {
                "CONTINUE"
            },
            |state: &mut GameState| state.story_next(),
        )
        .absolute(125.0, 700.0)
        .w(290.0)
        .h(58.0),
    );
    root
}

fn stage_select_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_mirror_library.png"));
    root = root.child(overlay(0.015, 0.01, 0.05, 0.72));
    root = root.child(
        text("CHOOSE A STAGE")
            .font(TextStyle::new(28.0, 760.0))
            .color(INK)
            .absolute(34.0, 48.0),
    );
    root = root.child(
        text(format!("SCORE WALLET  {}", state.save.score))
            .font(TextStyle::new(13.0, 650.0))
            .color(GOLD)
            .absolute(35.0, 91.0),
    );

    let mut cards = col().absolute(28.0, 145.0).w(484.0).gap(10.0);
    for (index, stage) in STAGES.iter().enumerate() {
        let unlocked = index <= state.save.unlocked_stage.min(4);
        let clear = state
            .save
            .cleared_stages
            .get(index)
            .copied()
            .unwrap_or(false);
        let card = row()
            .key(format!("stage-card-{index}"))
            .w(484.0)
            .h(112.0)
            .radius(14.0)
            .fill(if unlocked {
                PANEL
            } else {
                Color {
                    r: 0.03,
                    g: 0.025,
                    b: 0.06,
                    a: 0.82,
                }
            })
            .border(
                1.0,
                if clear {
                    GOLD.alpha(0.75)
                } else {
                    Color::WHITE.alpha(0.12)
                },
            )
            .disabled(!unlocked)
            .on_press(move |state: &mut GameState| state.start_stage(index));
        let thumb = image_el(state, stage.background, 0.0, 0.0, 102.0, 112.0)
            .unwrap_or_else(|| el().size(102.0, 112.0));
        let status = if !unlocked {
            "LOCKED"
        } else if clear {
            "CLEARED"
        } else {
            "NEW"
        };
        let score = state.save.best_scores.get(index).copied().unwrap_or(0);
        let card = card.child(thumb).child(
            col()
                .px(14.0)
                .grow(1.0)
                .gap(5.0)
                .child(
                    text(stage.title)
                        .font(TextStyle::new(17.0, 700.0))
                        .color(if unlocked { INK } else { MUTED }),
                )
                .child(
                    text(stage.subtitle)
                        .font(TextStyle::new(11.5, 450.0))
                        .color(MUTED)
                        .w(335.0)
                        .wrap(),
                )
                .child(
                    text(format!("{status}   BEST {score}").as_str())
                        .font(TextStyle::new(11.0, 650.0))
                        .color(if clear { GOLD } else { BLUE }),
                ),
        );
        cards = cards.child(card);
    }
    root = root.child(cards);
    root = root.child(
        button("SCORE SHOP", |state: &mut GameState| state.open_shop())
            .absolute(38.0, 850.0)
            .w(220.0)
            .h(52.0),
    );
    root = root.child(
        button("CONTROLS", |state: &mut GameState| state.open_controls())
            .absolute(282.0, 850.0)
            .w(220.0)
            .h(52.0)
            .secondary(),
    );
    root
}

fn shop_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_queen_palace.png"));
    root = root.child(overlay(0.015, 0.008, 0.04, 0.76));
    root = root.child(
        text("SCORE SHOP")
            .font(TextStyle::new(28.0, 760.0))
            .color(GOLD)
            .absolute(34.0, 45.0),
    );
    root = root.child(
        text(format!("BALANCE  {}", state.save.score))
            .font(TextStyle::new(14.0, 650.0))
            .color(INK)
            .absolute(35.0, 90.0),
    );

    root = root.child(
        button("HEAL +40 HP   800", |state: &mut GameState| {
            state.buy_heal()
        })
        .absolute(34.0, 145.0)
        .w(232.0)
        .h(64.0),
    );
    root = root.child(
        button("POWER +1   1400", |state: &mut GameState| state.buy_power())
            .absolute(274.0, 145.0)
            .w(232.0)
            .h(64.0),
    );
    root = root.child(
        button("SP +60   1000", |state: &mut GameState| state.buy_sp())
            .absolute(34.0, 220.0)
            .w(232.0)
            .h(64.0),
    );
    root = root.child(
        button("BACK", |state: &mut GameState| state.open_stages())
            .absolute(274.0, 220.0)
            .w(232.0)
            .h(64.0)
            .secondary(),
    );
    root = root.child(
        text("MAGIC ORBS")
            .font(TextStyle::new(16.0, 700.0))
            .color(INK)
            .absolute(35.0, 320.0),
    );

    for (index, orb) in Orb::ALL.into_iter().enumerate() {
        let x = 28.0 + (index % 2) as f32 * 250.0;
        let y = 360.0 + (index / 2) as f32 * 170.0;
        let owned = state.save.owned_orbs.contains(&orb);
        let equipped = state.save.equipped_orb == orb;
        let label = if equipped {
            "EQUIPPED".to_string()
        } else if owned {
            "SELECT".to_string()
        } else {
            orb.cost().to_string()
        };
        let mut card = el()
            .key(format!("orb-{orb:?}"))
            .absolute(x, y)
            .w(232.0)
            .h(150.0)
            .radius(14.0)
            .fill(PANEL)
            .border(
                1.0,
                if equipped {
                    GOLD
                } else {
                    Color::WHITE.alpha(0.14)
                },
            )
            .on_press(move |state: &mut GameState| state.buy_orb(orb));
        if let Some(image) = image_el(state, orb.image(), 10.0, 8.0, 72.0, 72.0) {
            card = card.child(image);
        }
        card = card.child(
            col()
                .absolute(88.0, 12.0)
                .w(132.0)
                .gap(4.0)
                .child(
                    text(orb.short_name())
                        .font(TextStyle::new(15.0, 720.0))
                        .color(INK),
                )
                .child(
                    text(orb.description())
                        .font(TextStyle::new(10.5, 430.0))
                        .color(MUTED)
                        .w(132.0)
                        .wrap(),
                )
                .child(
                    text(label)
                        .font(TextStyle::new(11.0, 700.0))
                        .color(if equipped { GOLD } else { BLUE }),
                ),
        );
        root = root.child(card);
    }

    root = root.child(
        text(format!(
            "RESERVES   HEAL {}   POWER {}   SP {}",
            state.save.healing_stock, state.save.power_stock, state.save.sp_stock
        ))
        .font(TextStyle::new(11.5, 600.0))
        .color(MUTED)
        .absolute(36.0, 730.0),
    );
    root = root.child(
        button("BACK TO STAGES", |state: &mut GameState| {
            state.open_stages()
        })
        .absolute(115.0, 825.0)
        .w(310.0)
        .h(56.0),
    );
    root = root.child(notice_el(state));
    root
}

fn controls_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_card_clockwork.png"));
    root = root.child(overlay(0.015, 0.01, 0.05, 0.76));
    root = root.child(
        text("HOW TO PLAY")
            .font(TextStyle::new(28.0, 760.0))
            .color(GOLD)
            .absolute(34.0, 55.0),
    );
    let instructions = [
        (
            "PC",
            "Arrow keys / WASD move. Z fires. X casts the trump-card storm. Hold Shift to focus.",
        ),
        (
            "TOUCH",
            "Drag anywhere on the field to move and fire. Use the FOCUS, SHOT and SPELL buttons.",
        ),
        (
            "FOCUS",
            "Focus slows Alice, reveals the hitbox, and narrows her shots. You are invulnerable for 60 frames after a hit.",
        ),
        (
            "ORBS",
            "Buy or bind an orb in the score shop. Stronger magic fills SP more slowly.",
        ),
        (
            "GOAL",
            "Clear four stages to unlock Alice Zero. Cleared stages can always be replayed.",
        ),
    ];
    let mut panel = col().absolute(42.0, 155.0).w(456.0).gap(20.0);
    for (label, body) in instructions {
        panel = panel.child(
            col()
                .w(456.0)
                .gap(4.0)
                .child(text(label).font(TextStyle::new(13.0, 760.0)).color(ROSE))
                .child(
                    text(body)
                        .font(TextStyle::new(14.0, 440.0))
                        .color(INK)
                        .w(456.0)
                        .wrap(),
                ),
        );
    }
    root = root.child(panel);
    root = root.child(
        button("BACK", |state: &mut GameState| {
            if state.save.story_seen {
                state.open_stages();
            } else {
                state.screen = Screen::Title;
            }
        })
        .absolute(155.0, 830.0)
        .w(230.0)
        .h(56.0),
    );
    root
}

fn dialogue_screen(state: &GameState) -> El {
    let Some(run) = state.run.as_ref() else {
        return el();
    };
    let stage = &STAGES[run.stage.min(STAGES.len() - 1)];
    let page = state.dialogue_page.min(stage.dialogue.len() - 1);
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, stage.background));
    root = root.child(overlay(0.01, 0.005, 0.04, 0.48));
    if let Some(boss) = image_el(state, stage.boss_image, 130.0, 165.0, 280.0, 370.0) {
        root = root.child(boss);
    }
    root = root.child(
        text(stage.boss_name.to_uppercase().as_str())
            .font(TextStyle::new(24.0, 760.0))
            .color(GOLD)
            .absolute(38.0, 85.0)
            .w(464.0),
    );
    root = root.child(
        el().absolute(28.0, 610.0)
            .w(484.0)
            .h(210.0)
            .radius(18.0)
            .fill(PANEL)
            .border(1.0, GOLD.alpha(0.45))
            .child(
                text(stage.dialogue[page])
                    .font(TextStyle::new(17.0, 470.0))
                    .color(INK)
                    .absolute(24.0, 28.0)
                    .w(436.0)
                    .wrap(),
            ),
    );
    root = root.child(
        button(
            if page + 1 == stage.dialogue.len() {
                "FIGHT!"
            } else {
                "CONTINUE"
            },
            |state: &mut GameState| state.dialogue_next(),
        )
        .absolute(120.0, 842.0)
        .w(300.0)
        .h(58.0),
    );
    root
}

fn playing_screen(state: &GameState) -> El {
    let Some(run) = state.run.as_ref() else {
        return el();
    };
    let stage = &STAGES[run.stage.min(STAGES.len() - 1)];
    let mut root =
        el().size(GAME_WIDTH, GAME_HEIGHT)
            .on_drag(|state: &mut GameState, drag: &mut Drag, _| {
                state.pointer_drag(drag.phase, drag.x, drag.y);
            });
    root = root.child(background(state, stage.background));
    root = root.child(overlay(0.005, 0.003, 0.025, 0.18));

    for item in run.items.iter().filter(|item| item.active) {
        let name = match item.kind {
            ItemKind::Heal => "item_heal.png",
            ItemKind::Power => "item_power.png",
            ItemKind::Sp => "item_sp.png",
            ItemKind::OrbAzureRose => "orb_azure_rose.png",
            ItemKind::OrbChronoGear => "orb_chrono_gear.png",
            ItemKind::OrbMirrorPrism => "orb_mirror_prism.png",
            ItemKind::OrbCrimsonCrown => "orb_crimson_crown.png",
        };
        if let Some(image) = image_el(state, name, item.x - 22.0, item.y - 22.0, 44.0, 44.0) {
            root = root.child(image);
        }
    }

    for enemy in run.enemies.iter().filter(|enemy| enemy.active) {
        if enemy.is_card {
            continue;
        }
        let size = enemy.radius * 2.9;
        if let Some(image) = image_el(
            state,
            enemy.kind.image(),
            enemy.x - size * 0.5,
            enemy.y - size * 0.58,
            size,
            size,
        ) {
            root = root.child(image);
        }
    }

    if let Some(boss) = run.boss {
        if let Some(image) = image_el(
            state,
            STAGES[run.stage.min(STAGES.len() - 1)].boss_image,
            boss.x - 92.0,
            boss.y - 105.0,
            184.0,
            210.0,
        ) {
            root = root.child(image);
        }
    }

    root = root.child(bullet_shape(&run.enemy_bullets, &run.player_bullets, run));

    if let Some(hero) = image_el(
        state,
        "hero_alice.png",
        run.player.x - 38.0,
        run.player.y - 92.0,
        76.0,
        108.0,
    ) {
        root = root.child(hero.opacity(
            if run.player.invulnerable > 0 && (run.elapsed * 18.0).fract() > 0.45 {
                0.38
            } else {
                1.0
            },
        ));
    }

    root = root.child(game_hud(state, run));
    root = root.child(touch_controls(state));

    if run.flash > 0.0 {
        root = root.child(overlay(0.9, 0.05, 0.16, run.flash * 0.35));
    }
    if run.spell_flash > 0.0 {
        root = root.child(overlay(0.55, 0.85, 1.0, run.spell_flash * 0.24));
    }
    if state.paused {
        root = root.child(pause_overlay(state));
    }
    root = root.child(notice_el(state));
    root
}

fn game_hud(_state: &GameState, run: &Run) -> El {
    let mut hud = el().size(GAME_WIDTH, 120.0).absolute(0.0, 0.0);
    hud = hud.child(el().absolute(0.0, 0.0).w(540.0).h(122.0).fill(Color {
        r: 0.02,
        g: 0.01,
        b: 0.05,
        a: 0.58,
    }));
    hud = hud.child(
        text(format!("SCORE {}", run.score))
            .font(TextStyle::new(12.0, 720.0))
            .color(GOLD)
            .absolute(18.0, 12.0),
    );
    hud = hud.child(
        text(format!("POWER {}", run.player.power))
            .font(TextStyle::new(11.0, 650.0))
            .color(MUTED)
            .absolute(18.0, 34.0),
    );
    let hp_width = (run.player.hp / run.player.max_hp).clamp(0.0, 1.0) * 214.0;
    hud = hud.child(
        el().absolute(18.0, 58.0)
            .w(218.0)
            .h(15.0)
            .radius(8.0)
            .fill(Color {
                r: 0.18,
                g: 0.05,
                b: 0.12,
                a: 0.9,
            }),
    );
    hud = hud.child(
        el().absolute(20.0, 60.0)
            .w(hp_width)
            .h(11.0)
            .radius(6.0)
            .fill(ROSE),
    );
    hud = hud.child(
        text(format!(
            "HP {}/{}",
            run.player.hp.ceil() as i32,
            run.player.max_hp as i32
        ))
        .font(TextStyle::new(9.5, 700.0))
        .color(INK)
        .absolute(242.0, 58.0),
    );
    let sp_width = (run.player.sp / run.player.max_sp).clamp(0.0, 1.0) * 214.0;
    hud = hud.child(
        el().absolute(18.0, 79.0)
            .w(218.0)
            .h(13.0)
            .radius(7.0)
            .fill(Color {
                r: 0.05,
                g: 0.1,
                b: 0.22,
                a: 0.9,
            }),
    );
    hud = hud.child(
        el().absolute(20.0, 81.0)
            .w(sp_width)
            .h(9.0)
            .radius(5.0)
            .fill(BLUE),
    );
    hud = hud.child(
        text(format!(
            "SP {}/{}  [{}]",
            run.player.sp.ceil() as i32,
            run.player.max_sp as i32,
            run.orb.short_name()
        ))
        .font(TextStyle::new(9.5, 700.0))
        .color(INK)
        .absolute(242.0, 78.0),
    );
    hud = hud.child(
        button("II", |state: &mut GameState| state.toggle_pause())
            .absolute(480.0, 12.0)
            .w(42.0)
            .h(38.0)
            .small(),
    );
    hud
}

fn touch_controls(state: &GameState) -> El {
    let mut controls = el().size(540.0, 960.0).absolute(0.0, 0.0);
    controls = controls.child(
        button("FOCUS", |_: &mut GameState| {})
            .absolute(344.0, 790.0)
            .w(82.0)
            .h(52.0)
            .small()
            .on_drag(
                |state: &mut GameState, drag: &mut Drag, _| match drag.phase {
                    Phase::Down => state.input.focus = true,
                    Phase::Up => state.input.focus = false,
                    Phase::Move => state.input.focus = true,
                },
            ),
    );
    controls = controls.child(
        button("SHOT", |_: &mut GameState| {})
            .absolute(434.0, 850.0)
            .w(82.0)
            .h(52.0)
            .small()
            .on_drag(
                |state: &mut GameState, drag: &mut Drag, _| match drag.phase {
                    Phase::Down => state.input.fire = true,
                    Phase::Up => state.input.fire = false,
                    Phase::Move => state.input.fire = true,
                },
            ),
    );
    controls = controls.child(
        button("SPELL", |_: &mut GameState| {})
            .absolute(338.0, 865.0)
            .w(88.0)
            .h(52.0)
            .small()
            .press_on_down()
            .on_press(|state: &mut GameState| state.input.special = true),
    );
    let _ = state;
    controls
}

fn pause_overlay(state: &GameState) -> El {
    let mut overlay = el().absolute(0.0, 0.0).w(540.0).h(960.0).fill(Color {
        r: 0.01,
        g: 0.005,
        b: 0.025,
        a: 0.78,
    });
    overlay = overlay.child(
        text("PAUSED")
            .font(TextStyle::new(34.0, 800.0))
            .color(GOLD)
            .absolute(145.0, 120.0)
            .w(250.0),
    );
    overlay = overlay.child(
        button("RESUME", |state: &mut GameState| state.toggle_pause())
            .absolute(135.0, 220.0)
            .w(270.0)
            .h(54.0),
    );
    overlay = overlay.child(
        text("SWAP ORB")
            .font(TextStyle::new(14.0, 700.0))
            .color(INK)
            .absolute(150.0, 315.0),
    );
    for (index, orb) in Orb::ALL.into_iter().enumerate() {
        if !state.save.owned_orbs.contains(&orb) {
            continue;
        }
        let equipped = state.save.equipped_orb == orb;
        let label = if equipped {
            format!("{}  EQUIPPED", orb.short_name())
        } else {
            orb.short_name().to_string()
        };
        overlay = overlay.child(
            button(&label, move |state: &mut GameState| state.buy_orb(orb))
                .absolute(70.0 + index as f32 * 102.0, 360.0)
                .w(94.0)
                .h(46.0)
                .small(),
        );
    }
    overlay = overlay.child(
        button("ABANDON STAGE", |state: &mut GameState| {
            state.paused = false;
            state.audio.stop_bgm();
            state.open_stages();
        })
        .absolute(125.0, 500.0)
        .w(290.0)
        .h(52.0)
        .secondary(),
    );
    overlay
}

fn results_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.015, 0.008, 0.045, 0.72));
    root = root.child(
        text(if state.result_cleared {
            "STAGE CLEARED"
        } else {
            "THE CARD FALLS"
        })
        .font(TextStyle::new(31.0, 790.0))
        .color(if state.result_cleared { GOLD } else { ROSE })
        .absolute(40.0, 155.0)
        .w(460.0),
    );
    root = root.child(
        text(format!("SCORE {}", state.result_score))
            .font(TextStyle::new(23.0, 720.0))
            .color(INK)
            .absolute(85.0, 245.0),
    );
    root = root.child(
        text(if state.result_cleared {
            "The kingdom remembers this victory. Your score is ready to spend."
        } else {
            "Alice fell, but the spell was not lost. Replay the stage and try a different orb."
        })
        .font(TextStyle::new(15.0, 450.0))
        .color(MUTED)
        .absolute(65.0, 315.0)
        .w(410.0)
        .wrap(),
    );
    root = root.child(
        button("RETRY", |state: &mut GameState| state.retry_stage())
            .absolute(55.0, 500.0)
            .w(200.0)
            .h(56.0),
    );
    root = root.child(
        button("SHOP", |state: &mut GameState| state.open_shop())
            .absolute(285.0, 500.0)
            .w(200.0)
            .h(56.0)
            .secondary(),
    );
    root = root.child(
        button("STAGE SELECT", |state: &mut GameState| state.open_stages())
            .absolute(105.0, 590.0)
            .w(330.0)
            .h(56.0),
    );
    root
}

fn ending_screen(state: &GameState) -> El {
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.01, 0.005, 0.035, 0.48));
    if let Some(hero) = image_el(state, "hero_alice.png", 155.0, 320.0, 230.0, 460.0) {
        root = root.child(hero);
    }
    root = root.child(
        text("THE KINGDOM WAKES")
            .font(TextStyle::new(29.0, 790.0))
            .color(GOLD)
            .absolute(35.0, 105.0)
            .w(470.0),
    );
    root = root.child(
        text("Alice Zero falls silent. The silver bell rings, and every sleeping court remembers its name. For one bright morning, the kingdom is yours.")
            .font(TextStyle::new(16.0, 460.0))
            .color(INK)
            .absolute(58.0, 175.0)
            .w(424.0)
            .wrap(),
    );
    root = root.child(
        text(format!("FINAL SCORE  {}", state.result_score))
            .font(TextStyle::new(18.0, 720.0))
            .color(GOLD)
            .absolute(125.0, 805.0),
    );
    root = root.child(
        button("RETURN TO THE KINGDOM", |state: &mut GameState| {
            state.open_stages()
        })
        .absolute(95.0, 855.0)
        .w(350.0)
        .h(54.0),
    );
    root
}

fn background(state: &GameState, name: &str) -> El {
    image_el(state, name, 0.0, 0.0, GAME_WIDTH, GAME_HEIGHT).unwrap_or_else(|| {
        el().size(GAME_WIDTH, GAME_HEIGHT).fill(Color {
            r: 0.03,
            g: 0.02,
            b: 0.07,
            a: 1.0,
        })
    })
}

fn image_el(state: &GameState, name: &str, x: f32, y: f32, width: f32, height: f32) -> Option<El> {
    let assets = state.assets.as_ref()?;
    let image = assets.image(name)?;
    Some(
        el().key(format!("image-{name}-{x:.1}-{y:.1}"))
            .absolute(x, y)
            .size(width, height)
            .pixels_fit(image.pixels(), SurfaceFit::Fit),
    )
}

fn overlay(r: f32, g: f32, b: f32, a: f32) -> El {
    el().absolute(0.0, 0.0)
        .w(GAME_WIDTH)
        .h(GAME_HEIGHT)
        .fill(Color { r, g, b, a })
}

fn notice_el(state: &GameState) -> El {
    if state.notice.is_empty() {
        return el();
    }
    el().absolute(50.0, 125.0)
        .w(440.0)
        .h(54.0)
        .radius(12.0)
        .fill(PANEL)
        .border(1.0, GOLD.alpha(0.5))
        .child(
            text(state.notice.as_str())
                .font(TextStyle::new(12.0, 620.0))
                .color(INK)
                .absolute(14.0, 15.0)
                .w(412.0)
                .wrap(),
        )
}

fn bullet_shape(enemy: &BulletPool, player: &BulletPool, run: &Run) -> El {
    let mut points = Vec::new();
    let mut colors = Vec::new();
    for index in 0..enemy.len() {
        if !enemy.active[index] {
            continue;
        }
        add_bullet(
            &mut points,
            &mut colors,
            enemy.x[index],
            enemy.y[index],
            enemy.angle[index],
            enemy.radius[index],
            enemy.kind[index],
            enemy.color[index],
        );
    }
    for index in 0..player.len() {
        if !player.active[index] {
            continue;
        }
        add_bullet(
            &mut points,
            &mut colors,
            player.x[index],
            player.y[index],
            player.angle[index],
            player.radius[index],
            player.kind[index],
            player.color[index],
        );
    }
    for enemy in run
        .enemies
        .iter()
        .filter(|enemy| enemy.active && enemy.is_card)
    {
        add_card(
            &mut points,
            &mut colors,
            enemy.x,
            enemy.y,
            enemy.card_angle,
            30.0,
            18.0,
            ROSE,
        );
    }
    if run.player.focused {
        add_circle(
            &mut points,
            &mut colors,
            run.player.x,
            run.player.y,
            7.0,
            Color::WHITE,
        );
        add_circle(
            &mut points,
            &mut colors,
            run.player.x,
            run.player.y,
            3.0,
            ROSE,
        );
    }
    canvas(
        Shape::new()
            .triangles(points, colors)
            .view_box(GAME_WIDTH, GAME_HEIGHT),
    )
    .absolute(0.0, 0.0)
    .size(GAME_WIDTH, GAME_HEIGHT)
}

fn add_bullet(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    angle: f32,
    radius: f32,
    kind: BulletKind,
    color: Color,
) {
    match kind {
        BulletKind::Needle | BulletKind::BossNeedle => {
            add_diamond(
                points,
                colors,
                x,
                y,
                angle,
                radius * 0.65,
                radius * 3.2,
                color,
            );
        }
        BulletKind::Card | BulletKind::BossCard => {
            add_card(
                points,
                colors,
                x,
                y,
                angle,
                radius * 2.4,
                radius * 3.0,
                color,
            );
        }
        _ => add_circle(points, colors, x, y, radius, color),
    }
}

fn add_circle(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    radius: f32,
    color: Color,
) {
    let segments = 8;
    for segment in 0..segments {
        let a = segment as f32 * std::f32::consts::TAU / segments as f32;
        let b = (segment + 1) as f32 * std::f32::consts::TAU / segments as f32;
        points.push([x, y]);
        points.push([x + a.cos() * radius, y + a.sin() * radius]);
        points.push([x + b.cos() * radius, y + b.sin() * radius]);
        colors.push(color);
    }
}

fn add_diamond(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    angle: f32,
    half_width: f32,
    half_height: f32,
    color: Color,
) {
    let (sin, cos) = angle.sin_cos();
    let local = [
        [-half_width, 0.0],
        [0.0, -half_height],
        [half_width, 0.0],
        [0.0, half_height],
    ];
    let world: Vec<[f32; 2]> = local
        .into_iter()
        .map(|[lx, ly]| [x + lx * cos - ly * sin, y + lx * sin + ly * cos])
        .collect();
    points.extend_from_slice(&[world[0], world[1], world[2]]);
    colors.push(color);
    points.extend_from_slice(&[world[0], world[2], world[3]]);
    colors.push(color);
}

fn add_card(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    angle: f32,
    half_width: f32,
    half_height: f32,
    color: Color,
) {
    let (sin, cos) = angle.sin_cos();
    let local = [
        [-half_width, -half_height],
        [half_width, -half_height],
        [half_width, half_height],
        [-half_width, half_height],
    ];
    let world: Vec<[f32; 2]> = local
        .into_iter()
        .map(|[lx, ly]| [x + lx * cos - ly * sin, y + lx * sin + ly * cos])
        .collect();
    points.extend_from_slice(&[world[0], world[1], world[2]]);
    colors.push(color);
    points.extend_from_slice(&[world[0], world[2], world[3]]);
    colors.push(color);
}

trait ButtonStyle: Sized {
    fn secondary(self) -> Self;
    fn small(self) -> Self;
}

impl ButtonStyle for El {
    fn secondary(mut self) -> Self {
        self = self
            .fill(Color {
                r: 0.16,
                g: 0.10,
                b: 0.28,
                a: 0.92,
            })
            .border(1.0, Color::WHITE.alpha(0.18));
        self
    }

    fn small(mut self) -> Self {
        self = self.radius(10.0);
        self
    }
}

fn button(label: &str, action: impl Fn(&mut GameState) + 'static) -> El {
    el().key(format!("button-{label}"))
        .role("button")
        .label(label)
        .h(54.0)
        .px(18.0)
        .center()
        .radius(13.0)
        .fill(Color {
            r: 0.43,
            g: 0.08,
            b: 0.20,
            a: 0.96,
        })
        .border(1.0, Color::WHITE.alpha(0.18))
        .shadow(
            8.0,
            24.0,
            Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.28,
            },
        )
        .on_press(action)
        .child(text(label).font(TextStyle::new(13.0, 720.0)).color(INK))
}
