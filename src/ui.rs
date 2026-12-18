use rune::{
    Color, Cx, Drag, El, KeyEvent, Phase, Shape, SurfaceFit, canvas, col, el, row, text,
    tok::TextStyle,
};

use crate::i18n::{
    TextKey, boss_name, dialogue_script, orb_description, orb_short_name, player_hit_anger,
    spell_finisher, spell_name, stage_subtitle, stage_title, story_pages, tr,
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
        Screen::Dialogue => playing_screen(state),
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
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_tea_garden.png"));
    root = root.child(overlay(0.02, 0.01, 0.06, 0.48));
    if let Some(hero) = image_el(state, "hero_alice.png", 315.0, 420.0, 210.0, 430.0) {
        root = root.child(hero);
    }
    root = root.child(
        text(tr(language, TextKey::TitleTop))
            .font(TextStyle::new(30.0, 700.0))
            .color(GOLD)
            .absolute(42.0, 92.0)
            .w(456.0),
    );
    root = root.child(
        text(tr(language, TextKey::TitleMain))
            .font(TextStyle::new(56.0, 800.0))
            .color(INK)
            .absolute(38.0, 132.0)
            .w(464.0),
    );
    root = root.child(
        text(tr(language, TextKey::TitleSubtitle))
            .font(TextStyle::new(14.0, 500.0))
            .color(MUTED)
            .absolute(43.0, 210.0)
            .w(454.0),
    );
    root = root.child(
        button(
            tr(language, TextKey::EnterKingdom),
            |state: &mut GameState| state.start_from_title(),
        )
        .absolute(105.0, 700.0)
        .w(330.0)
        .h(60.0),
    );
    root = root.child(
        button(tr(language, TextKey::HowToPlay), |state: &mut GameState| {
            state.open_controls()
        })
        .absolute(145.0, 775.0)
        .w(250.0)
        .h(48.0)
        .secondary(),
    );
    root = root.child(
        button(
            tr(language, TextKey::LanguageToggle),
            |state: &mut GameState| state.toggle_language(),
        )
        .absolute(384.0, 32.0)
        .w(122.0)
        .h(42.0)
        .small(),
    );
    root = root.child(
        text(format!(
            "{}  {}",
            tr(language, TextKey::Score),
            state.save.score
        ))
        .font(TextStyle::new(13.0, 650.0))
        .color(GOLD)
        .absolute(34.0, 900.0),
    );
    root
}

fn story_screen(state: &GameState) -> El {
    let language = state.save.language;
    let pages = story_pages(language);
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.015, 0.008, 0.045, 0.62));
    root = root.child(
        text(tr(language, TextKey::StoryTitle))
            .font(TextStyle::new(25.0, 750.0))
            .color(GOLD)
            .absolute(38.0, 80.0)
            .w(464.0),
    );
    root = root.child(
        text(pages[state.story_page.min(pages.len() - 1)])
            .font(TextStyle::new(18.0, 450.0))
            .color(INK)
            .absolute(48.0, 300.0)
            .w(444.0)
            .wrap(),
    );
    root = root.child(
        text(format!("{} / {}", state.story_page + 1, pages.len()))
            .font(TextStyle::new(12.0, 600.0))
            .color(MUTED)
            .absolute(235.0, 585.0),
    );
    root = root.child(
        button(
            if state.story_page + 1 == pages.len() {
                tr(language, TextKey::Begin)
            } else {
                tr(language, TextKey::Continue)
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
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_mirror_library.png"));
    root = root.child(overlay(0.015, 0.01, 0.05, 0.72));
    root = root.child(
        text(tr(language, TextKey::ChooseStage))
            .font(TextStyle::new(28.0, 760.0))
            .color(INK)
            .absolute(34.0, 48.0),
    );
    root = root.child(
        text(format!(
            "{}  {}",
            tr(language, TextKey::ScoreWallet),
            state.save.score
        ))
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
            tr(language, TextKey::Locked)
        } else if clear {
            tr(language, TextKey::Cleared)
        } else {
            tr(language, TextKey::New)
        };
        let score = state.save.best_scores.get(index).copied().unwrap_or(0);
        let card = card.child(thumb).child(
            col()
                .px(14.0)
                .grow(1.0)
                .gap(5.0)
                .child(
                    text(stage_title(language, index))
                        .font(TextStyle::new(17.0, 700.0))
                        .color(if unlocked { INK } else { MUTED }),
                )
                .child(
                    text(stage_subtitle(language, index))
                        .font(TextStyle::new(11.5, 450.0))
                        .color(MUTED)
                        .w(335.0)
                        .wrap(),
                )
                .child(
                    text(format!("{status}   {} {score}", tr(language, TextKey::Best)).as_str())
                        .font(TextStyle::new(11.0, 650.0))
                        .color(if clear { GOLD } else { BLUE }),
                ),
        );
        cards = cards.child(card);
    }
    root = root.child(cards);
    root = root.child(
        button(tr(language, TextKey::Back), |state: &mut GameState| {
            state.open_title()
        })
        .absolute(430.0, 36.0)
        .w(76.0)
        .h(40.0)
        .small(),
    );
    root = root.child(
        button(tr(language, TextKey::ScoreShop), |state: &mut GameState| {
            state.open_shop()
        })
        .absolute(38.0, 850.0)
        .w(220.0)
        .h(52.0),
    );
    root = root.child(
        button(tr(language, TextKey::Controls), |state: &mut GameState| {
            state.open_controls()
        })
        .absolute(282.0, 850.0)
        .w(220.0)
        .h(52.0)
        .secondary(),
    );
    root
}

fn shop_screen(state: &GameState) -> El {
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_queen_palace.png"));
    root = root.child(overlay(0.015, 0.008, 0.04, 0.76));
    root = root.child(
        text(tr(language, TextKey::ScoreShop))
            .font(TextStyle::new(28.0, 760.0))
            .color(GOLD)
            .absolute(34.0, 45.0),
    );
    root = root.child(
        text(format!(
            "{}  {}",
            tr(language, TextKey::Balance),
            state.save.score
        ))
        .font(TextStyle::new(14.0, 650.0))
        .color(INK)
        .absolute(35.0, 90.0),
    );

    root = root.child(
        button(
            tr(language, TextKey::HealButton),
            |state: &mut GameState| state.buy_heal(),
        )
        .absolute(34.0, 145.0)
        .w(232.0)
        .h(64.0),
    );
    root = root.child(
        button(
            tr(language, TextKey::PowerButton),
            |state: &mut GameState| state.buy_power(),
        )
        .absolute(274.0, 145.0)
        .w(232.0)
        .h(64.0),
    );
    root = root.child(
        button(tr(language, TextKey::SpButton), |state: &mut GameState| {
            state.buy_sp()
        })
        .absolute(34.0, 220.0)
        .w(232.0)
        .h(64.0),
    );
    root = root.child(
        button(tr(language, TextKey::Back), |state: &mut GameState| {
            state.open_stages()
        })
        .absolute(274.0, 220.0)
        .w(232.0)
        .h(64.0)
        .secondary(),
    );
    root = root.child(
        text(tr(language, TextKey::MagicOrbs))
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
            tr(language, TextKey::Equipped).to_string()
        } else if owned {
            tr(language, TextKey::Select).to_string()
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
                    text(orb_short_name(language, orb))
                        .font(TextStyle::new(15.0, 720.0))
                        .color(INK),
                )
                .child(
                    text(orb_description(language, orb))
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
        text(
            tr(language, TextKey::Reserves)
                .replacen("{}", &state.save.healing_stock.to_string(), 1)
                .replacen("{}", &state.save.power_stock.to_string(), 1)
                .replacen("{}", &state.save.sp_stock.to_string(), 1),
        )
        .font(TextStyle::new(11.5, 600.0))
        .color(MUTED)
        .absolute(36.0, 730.0),
    );
    root = root.child(
        button(
            tr(language, TextKey::BackToStages),
            |state: &mut GameState| state.open_stages(),
        )
        .absolute(115.0, 825.0)
        .w(310.0)
        .h(56.0),
    );
    root = root.child(notice_el(state));
    root
}

fn controls_screen(state: &GameState) -> El {
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_card_clockwork.png"));
    root = root.child(overlay(0.015, 0.01, 0.05, 0.76));
    root = root.child(
        text(tr(language, TextKey::HowToPlay))
            .font(TextStyle::new(28.0, 760.0))
            .color(GOLD)
            .absolute(34.0, 55.0),
    );
    let instructions = [
        (TextKey::Pc, TextKey::PcInstructions),
        (TextKey::Touch, TextKey::TouchInstructions),
        (TextKey::Focus, TextKey::FocusInstructions),
        (TextKey::Orbs, TextKey::OrbInstructions),
        (TextKey::Goal, TextKey::GoalInstructions),
    ];
    let mut panel = col().absolute(42.0, 155.0).w(456.0).gap(20.0);
    for (label, body) in instructions {
        let label = tr(language, label);
        let body = tr(language, body);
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
        button(tr(language, TextKey::Back), |state: &mut GameState| {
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

fn playing_screen(state: &GameState) -> El {
    let Some(run) = state.run.as_ref() else {
        return el();
    };
    let language = state.save.language;
    let stage = &STAGES[run.stage.min(STAGES.len() - 1)];
    let mut root =
        el().size(GAME_WIDTH, GAME_HEIGHT)
            .on_drag(|state: &mut GameState, drag: &mut Drag, _| {
                state.pointer_drag(drag.phase, drag.x, drag.y);
            });
    root = root.child(stage_background(state, run, stage.background));
    // keep a light dark veil for bullet readability (slightly stronger during scroll)
    let veil_a = if run.stage == 0 && run.phase == RunPhase::Waves && run.boss.is_none() {
        0.12
    } else {
        0.18
    };
    root = root.child(overlay(0.005, 0.003, 0.025, veil_a));
    if run.phase == RunPhase::Waves && run.boss.is_none() {
        root = root.child(speed_lines(run.wave_elapsed, SCROLL_BASE_SPEED + run.stage as f32 * 14.0));
    }

    if run.phase == RunPhase::Boss
        && let Some(boss) = run.boss
    {
        root = root.child(safe_lane_el(language, &boss));
    }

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
        let animated =
            matches!(boss.mode, BossMode::CutIn | BossMode::Spell) && run.phase == RunPhase::Boss;
        let image = if animated {
            image_el(
                state,
                boss_animation_image(run.stage),
                boss.x - 120.0,
                boss.y - 125.0,
                240.0,
                240.0,
            )
            .or_else(|| {
                image_el(
                    state,
                    stage.boss_image,
                    boss.x - 92.0,
                    boss.y - 105.0,
                    184.0,
                    210.0,
                )
            })
        } else {
            image_el(
                state,
                stage.boss_image,
                boss.x - 92.0,
                boss.y - 105.0,
                184.0,
                210.0,
            )
        };
        if let Some(image) = image {
            root = root.child(image.opacity(if boss.hit_flash > 0 { 0.72 } else { 1.0 }));
        }
    }

    root = root.child(bullet_shape(&run.enemy_bullets, &run.player_bullets, run));

    if run.phase == RunPhase::BossEntering {
        root = root.child(boss_entrance_el(language, run.stage));
    }
    if run.phase == RunPhase::BossDialogue {
        root = root.child(dialogue_el(state, run));
    }
    if let Some(boss) = run.boss {
        if matches!(boss.mode, BossMode::CutIn | BossMode::FinisherLine)
            && run.phase == RunPhase::Boss
        {
            root = root.child(spell_overlay(language, &boss));
        }
    }

    // Alice is deliberately drawn after dialogue and spell panels so she never
    // disappears behind real-time conversation presentation.
    let hero = if run.player.active_spell.is_some() {
        image_el(
            state,
            "anim_hero_alice.webp",
            run.player.x - 58.0,
            run.player.y - 104.0,
            116.0,
            116.0,
        )
        .or_else(|| {
            image_el(
                state,
                "hero_alice.png",
                run.player.x - 38.0,
                run.player.y - 92.0,
                76.0,
                108.0,
            )
        })
    } else {
        image_el(
            state,
            "hero_alice.png",
            run.player.x - 38.0,
            run.player.y - 92.0,
            76.0,
            108.0,
        )
    };
    if let Some(hero) = hero {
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

fn boss_animation_image(stage: usize) -> &'static str {
    match stage {
        0 => "anim_boss_luna.webp",
        1 => "anim_boss_chronoa.webp",
        2 => "anim_boss_chatnoir.webp",
        3 => "anim_boss_rouge.webp",
        _ => "anim_boss_alice_zero.webp",
    }
}

fn safe_lane_el(language: Language, boss: &Boss) -> El {
    let mut lane = el()
        .absolute(boss.safe_lane_x - 18.0, 320.0)
        .w(36.0)
        .h(GAME_HEIGHT - 354.0)
        .fill(Color {
            r: 0.35,
            g: 0.85,
            b: 1.0,
            a: if boss.mode == BossMode::CutIn {
                0.15
            } else {
                0.045
            },
        })
        .border(
            1.0,
            BLUE.alpha(if boss.mode == BossMode::CutIn {
                0.55
            } else {
                0.12
            }),
        );
    if boss.mode == BossMode::CutIn {
        lane = lane.child(
            text(format!(
                "{}  x={}",
                tr(language, TextKey::SafeLane),
                boss.safe_lane_x as i32
            ))
            .font(TextStyle::new(10.0, 700.0))
            .color(BLUE)
            .absolute(-42.0, 12.0)
            .w(120.0),
        );
    }
    lane
}

fn boss_entrance_el(language: Language, stage: usize) -> El {
    el().absolute(30.0, 355.0)
        .w(480.0)
        .h(94.0)
        .radius(16.0)
        .fill(PANEL)
        .border(1.0, GOLD.alpha(0.55))
        .child(
            text(boss_name(language, stage))
                .font(TextStyle::new(24.0, 760.0))
                .color(GOLD)
                .absolute(20.0, 25.0)
                .w(440.0)
                .wrap(),
        )
}

fn dialogue_el(state: &GameState, run: &Run) -> El {
    let language = state.save.language;
    let pages = dialogue_script(language, run.stage);
    let page = state.dialogue_page.min(pages.len() - 1);
    let line = pages[page];
    let interrupted = run.dialogue_anger_timer > 0.0;
    let speaker = if interrupted || line.speaker == Speaker::Boss {
        boss_name(language, run.stage)
    } else {
        tr(language, TextKey::Alice)
    };
    let body = if interrupted {
        player_hit_anger(language, run.stage, run.dialogue_anger_count > 1)
    } else {
        line.text(language)
    };
    let button_label = if page + 1 == pages.len() {
        tr(language, TextKey::Fight)
    } else {
        tr(language, TextKey::Next)
    };
    el().absolute(24.0, 590.0)
        .w(492.0)
        .h(194.0)
        .radius(16.0)
        .fill(PANEL)
        .border(
            1.0,
            if interrupted {
                ROSE
            } else if line.speaker == Speaker::Alice {
                BLUE
            } else {
                GOLD
            }
            .alpha(0.65),
        )
        .child(
            text(speaker)
                .font(TextStyle::new(13.0, 740.0))
                .color(GOLD)
                .absolute(18.0, 12.0)
                .w(450.0),
        )
        .child(
            text(body)
                .font(TextStyle::new(15.0, 460.0))
                .color(INK)
                .absolute(18.0, 43.0)
                .w(454.0)
                .wrap(),
        )
        .child(
            text(tr(language, TextKey::DialogueMovement))
                .font(TextStyle::new(8.5, 540.0))
                .color(MUTED)
                .absolute(18.0, 132.0)
                .w(315.0)
                .wrap(),
        )
        .child(
            text(tr(language, TextKey::AutoAdvanceHint))
                .font(TextStyle::new(8.5, 540.0))
                .color(BLUE)
                .absolute(18.0, 157.0)
                .w(315.0)
                .wrap(),
        )
        .child(
            button(button_label, |state: &mut GameState| state.dialogue_next())
                .absolute(348.0, 132.0)
                .w(126.0)
                .h(44.0)
                .small()
                .disabled(interrupted)
                .press_on_down(),
        )
}

fn spell_overlay(language: Language, boss: &Boss) -> El {
    let spell = spell_for_slot(boss.kind, boss.spell_index);
    if boss.mode == BossMode::CutIn {
        el().absolute(30.0, 350.0)
            .w(480.0)
            .h(142.0)
            .radius(16.0)
            .fill(PANEL)
            .border(2.0, GOLD.alpha(0.8))
            .child(
                text(tr(language, TextKey::SpellCard))
                    .font(TextStyle::new(12.0, 700.0))
                    .color(GOLD)
                    .absolute(20.0, 15.0),
            )
            .child(
                text(spell_name(language, spell))
                    .font(TextStyle::new(23.0, 780.0))
                    .color(INK)
                    .absolute(20.0, 45.0)
                    .w(440.0)
                    .wrap(),
            )
            .child(
                text(format!(
                    "{}  x={}  /  {:.1}s",
                    tr(language, TextKey::SafeLane),
                    boss.safe_lane_x as i32,
                    CUT_IN_DISPLAY_SECONDS
                ))
                .font(TextStyle::new(11.0, 600.0))
                .color(BLUE)
                .absolute(20.0, 106.0),
            )
    } else {
        el().absolute(30.0, 300.0)
            .w(480.0)
            .h(90.0)
            .radius(16.0)
            .fill(PANEL)
            .border(1.0, ROSE.alpha(0.65))
            .child(
                text(spell_finisher(language, spell))
                    .font(TextStyle::new(17.0, 600.0))
                    .color(INK)
                    .absolute(20.0, 24.0)
                    .w(440.0)
                    .wrap(),
            )
    }
}

const CUT_IN_DISPLAY_SECONDS: f32 = 2.2;

fn game_hud(state: &GameState, run: &Run) -> El {
    let language = state.save.language;
    let mut hud = el().size(GAME_WIDTH, 120.0).absolute(0.0, 0.0);
    hud = hud.child(el().absolute(0.0, 0.0).w(540.0).h(122.0).fill(Color {
        r: 0.02,
        g: 0.01,
        b: 0.05,
        a: 0.58,
    }));
    hud = hud.child(
        text(format!("{} {}", tr(language, TextKey::Score), run.score))
            .font(TextStyle::new(12.0, 720.0))
            .color(GOLD)
            .absolute(18.0, 12.0),
    );
    hud = hud.child(
        text(format!(
            "{} {}",
            tr(language, TextKey::Power),
            run.player.power
        ))
        .font(TextStyle::new(11.0, 650.0))
        .color(MUTED)
        .absolute(18.0, 34.0),
    );
    if run.player.focused {
        hud = hud.child(
            text(tr(language, TextKey::SlowOn))
                .font(TextStyle::new(10.0, 760.0))
                .color(BLUE)
                .absolute(372.0, 38.0),
        );
    }
    if run.player.sp >= run.orb.sp_cost() {
        hud = hud.child(
            text(tr(language, TextKey::SpecialReady))
                .font(TextStyle::new(9.0, 700.0))
                .color(GOLD)
                .absolute(360.0, 58.0),
        );
    }
    let hp_ratio = (run.player.hp / run.player.max_hp).clamp(0.0, 1.0);
    if hp_ratio < 0.3 {
        let pulse = (run.elapsed * 7.0).sin() * 0.5 + 0.5;
        hud = hud.child(
            el().absolute(16.0, 56.0)
                .w(222.0)
                .h(19.0)
                .radius(9.0)
                .border(2.0, ROSE.alpha(0.25 + pulse * 0.6)),
        );
    }
    let hp_width = hp_ratio * 214.0;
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
            orb_short_name(language, run.orb)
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
    let language = state.save.language;
    let spell_ready = state.run.as_ref().is_some_and(|run| {
        run.player.sp >= run.orb.sp_cost() && run.player.active_spell.is_none()
    });
    let mut controls = el().size(540.0, 960.0).absolute(0.0, 0.0);
    let focus_label = if state.input.focus {
        format!("{} ●", tr(language, TextKey::Focus))
    } else {
        tr(language, TextKey::Focus).to_string()
    };
    controls = controls.child(
        text(tr(language, TextKey::BattleHint))
            .font(TextStyle::new(9.0, 560.0))
            .color(MUTED)
            .absolute(34.0, 724.0)
            .w(280.0)
            .wrap(),
    );
    controls = controls.child(
        button(&focus_label, |_: &mut GameState| {})
            .absolute(34.0, 790.0)
            .w(108.0)
            .h(60.0)
            .small()
            .on_drag(|state: &mut GameState, drag: &mut Drag, _| {
                state.focus_drag(drag.phase, drag.x, drag.y);
            }),
    );
    controls = controls.child(
        button(tr(language, TextKey::Shot), |_: &mut GameState| {})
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
        button(tr(language, TextKey::Spell), |_: &mut GameState| {})
            .absolute(338.0, 865.0)
            .w(88.0)
            .h(52.0)
            .small()
            .press_on_down()
            .border(
                2.0,
                if spell_ready {
                    GOLD
                } else {
                    Color::WHITE.alpha(0.18)
                },
            )
            .on_press(|state: &mut GameState| state.input.special_requested = true),
    );
    controls
}

fn pause_overlay(state: &GameState) -> El {
    let language = state.save.language;
    let mut overlay = el().absolute(0.0, 0.0).w(540.0).h(960.0).fill(Color {
        r: 0.01,
        g: 0.005,
        b: 0.025,
        a: 0.78,
    });
    overlay = overlay.child(
        text(tr(language, TextKey::Paused))
            .font(TextStyle::new(34.0, 800.0))
            .color(GOLD)
            .absolute(145.0, 120.0)
            .w(250.0),
    );
    overlay = overlay.child(
        button(tr(language, TextKey::Resume), |state: &mut GameState| {
            state.toggle_pause()
        })
        .absolute(135.0, 220.0)
        .w(270.0)
        .h(54.0),
    );
    overlay = overlay.child(
        text(tr(language, TextKey::SwapOrb))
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
            format!(
                "{}  {}",
                orb_short_name(language, orb),
                tr(language, TextKey::Equipped)
            )
        } else {
            orb_short_name(language, orb).to_string()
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
        button(
            tr(language, TextKey::AbandonStage),
            |state: &mut GameState| {
                state.paused = false;
                state.audio.stop_bgm();
                state.open_stages();
            },
        )
        .absolute(125.0, 500.0)
        .w(290.0)
        .h(52.0)
        .secondary(),
    );
    overlay = overlay.child(
        button(
            tr(language, TextKey::LanguageToggle),
            |state: &mut GameState| state.toggle_language(),
        )
        .absolute(155.0, 585.0)
        .w(230.0)
        .h(48.0)
        .secondary(),
    );
    overlay
}

fn results_screen(state: &GameState) -> El {
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.015, 0.008, 0.045, 0.72));
    root = root.child(
        text(if state.result_cleared {
            tr(language, TextKey::StageCleared)
        } else {
            tr(language, TextKey::StageFailed)
        })
        .font(TextStyle::new(31.0, 790.0))
        .color(if state.result_cleared { GOLD } else { ROSE })
        .absolute(40.0, 155.0)
        .w(460.0),
    );
    root = root.child(
        text(format!(
            "{} {}",
            tr(language, TextKey::Score),
            state.result_score
        ))
        .font(TextStyle::new(23.0, 720.0))
        .color(INK)
        .absolute(85.0, 245.0),
    );
    root = root.child(
        text(if state.result_cleared {
            tr(language, TextKey::ResultClearBody)
        } else {
            tr(language, TextKey::ResultFailBody)
        })
        .font(TextStyle::new(15.0, 450.0))
        .color(MUTED)
        .absolute(65.0, 315.0)
        .w(410.0)
        .wrap(),
    );
    root = root.child(
        button(tr(language, TextKey::Retry), |state: &mut GameState| {
            state.retry_stage()
        })
        .absolute(55.0, 500.0)
        .w(200.0)
        .h(56.0),
    );
    root = root.child(
        button(tr(language, TextKey::Shop), |state: &mut GameState| {
            state.open_shop()
        })
        .absolute(285.0, 500.0)
        .w(200.0)
        .h(56.0)
        .secondary(),
    );
    root = root.child(
        button(
            tr(language, TextKey::StageSelect),
            |state: &mut GameState| state.open_stages(),
        )
        .absolute(105.0, 590.0)
        .w(330.0)
        .h(56.0),
    );
    root
}

fn ending_screen(state: &GameState) -> El {
    let language = state.save.language;
    let mut root = el().size(GAME_WIDTH, GAME_HEIGHT);
    root = root.child(background(state, "bg_wonderland_abyss.png"));
    root = root.child(overlay(0.01, 0.005, 0.035, 0.48));
    if let Some(hero) = image_el(state, "hero_alice.png", 155.0, 320.0, 230.0, 460.0) {
        root = root.child(hero);
    }
    root = root.child(
        text(tr(language, TextKey::EndingTitle))
            .font(TextStyle::new(29.0, 790.0))
            .color(GOLD)
            .absolute(35.0, 105.0)
            .w(470.0),
    );
    root = root.child(
        text(tr(language, TextKey::EndingBody))
            .font(TextStyle::new(16.0, 460.0))
            .color(INK)
            .absolute(58.0, 175.0)
            .w(424.0)
            .wrap(),
    );
    root = root.child(
        text(format!(
            "{}  {}",
            tr(language, TextKey::FinalScore),
            state.result_score
        ))
        .font(TextStyle::new(18.0, 720.0))
        .color(GOLD)
        .absolute(125.0, 805.0),
    );
    root = root.child(
        button(
            tr(language, TextKey::ReturnKingdom),
            |state: &mut GameState| state.open_stages(),
        )
        .absolute(95.0, 855.0)
        .w(350.0)
        .h(54.0),
    );
    root
}

const SCROLL_BASE_SPEED: f32 = 140.0;
const BG_SCROLL_ASPECT: f32 = 1792.0 / 592.0; // generated backgrounds are 592x1792 portrait
const FX_SCROLL_ASPECT: f32 = 1376.0 / 768.0; // keyed foreground motes are 768x1376
const SCROLL_BACKGROUNDS: [&str; 5] = [
    "bg_stage1_scroll.png",
    "bg_stage2_scroll.png",
    "bg_stage3_scroll.png",
    "bg_stage4_scroll.png",
    "bg_stage5_scroll.png",
];

// Wave/play only: upward-scrolling background for speed feel.
// Boss arrival/dialogue/boss/clear phases keep the static stage background.
fn stage_background(state: &GameState, run: &Run, static_bg: &'static str) -> El {
    let is_wave = run.phase == RunPhase::Waves && run.boss.is_none();
    if is_wave {
        let name = SCROLL_BACKGROUNDS[run.stage.min(SCROLL_BACKGROUNDS.len() - 1)];
        let speed = SCROLL_BASE_SPEED + run.stage as f32 * 14.0;
        let mut root =
            scrolling_background(state, name, run.wave_elapsed, speed, BG_SCROLL_ASPECT, 1.0)
                .unwrap_or_else(|| background(state, static_bg));
        // 前景の光の粒・花びらを速い速度で重ねて奥行きを出す
        if let Some(fx) = scrolling_background(
            state,
            "fx_scroll_motes.png",
            run.wave_elapsed,
            speed * 1.9,
            FX_SCROLL_ASPECT,
            0.55,
        ) {
            root = root.child(fx);
        }
        root
    } else {
        background(state, static_bg)
    }
}

// Fast translucent streaks add a sense of rushing forward on top of the scroll.
fn speed_lines(elapsed: f32, speed: f32) -> El {
    let mut layer = el().absolute(0.0, 0.0).size(GAME_WIDTH, GAME_HEIGHT);
    for i in 0..14 {
        let seed = (i as f32 * 0.618_034).fract();
        let x = (seed * GAME_WIDTH).round();
        let h = 60.0 + (i % 4) as f32 * 34.0;
        let travel = elapsed * speed * 1.8 + seed * 1200.0;
        let y = travel % (GAME_HEIGHT + h) - h;
        layer = layer.child(
            el().absolute(x, y)
                .w(2.0)
                .h(h)
                .fill(Color { r: 1.0, g: 0.95, b: 0.85, a: 0.10 }),
        );
    }
    layer
}

fn scrolling_background(
    state: &GameState,
    name: &str,
    elapsed: f32,
    speed: f32,
    aspect: f32,
    opacity: f32,
) -> Option<El> {
    let assets = state.assets.as_ref()?;
    let image = assets.image(name)?;
    let tile_h = GAME_WIDTH * aspect;
    // プレイヤーが上へ進む＝景色は下へ流れる（上向きオフセットの逆）
    let offset = (elapsed.max(0.0) * speed) % tile_h;
    let y0 = offset - tile_h;
    let y1 = offset;

    Some(
        el().absolute(0.0, 0.0)
            .size(GAME_WIDTH, GAME_HEIGHT)
            .opacity(opacity)
            .child(
                el().key(format!("scroll-bg-{name}-a"))
                    .absolute(0.0, y0)
                    .size(GAME_WIDTH, tile_h)
                    .pixels_fit(image.pixels(), SurfaceFit::Fill),
            )
            .child(
                el().key(format!("scroll-bg-{name}-b"))
                    .absolute(0.0, y1)
                    .size(GAME_WIDTH, tile_h)
                    .pixels_fit(image.pixels(), SurfaceFit::Fill),
            ),
    )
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
    let mut points = Vec::with_capacity(8192);
    let mut colors = Vec::with_capacity(8192);
    if let Some(telegraph) = run.telegraph {
        let charge = (1.0 - telegraph.timer / telegraph.duration.max(0.001)).clamp(0.0, 1.0);
        let pulse = 0.35 + charge * 0.25 + (telegraph.timer * 28.0).sin().abs() * 0.40;
        let color = Color {
            r: 1.0,
            g: 0.16,
            b: 0.24,
            a: pulse,
        };
        let length = 1100.0;
        add_card(
            &mut points,
            &mut colors,
            telegraph.x + telegraph.angle.cos() * length * 0.5,
            telegraph.y + telegraph.angle.sin() * length * 0.5,
            telegraph.angle,
            length * 0.5,
            1.5,
            color,
        );
        add_circle(
            &mut points,
            &mut colors,
            telegraph.x,
            telegraph.y,
            12.0,
            color,
        );
    }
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
    for enemy in run.enemies.iter().filter(|enemy| enemy.active) {
        let aura = match enemy.variant {
            EnemyVariant::Normal => None,
            EnemyVariant::Swift => Some(Color {
                r: 0.20,
                g: 0.85,
                b: 1.0,
                a: 0.55,
            }),
            EnemyVariant::Armored => Some(Color {
                r: 1.0,
                g: 0.55,
                b: 0.16,
                a: 0.62,
            }),
        };
        if let Some(color) = aura {
            add_ring(
                &mut points,
                &mut colors,
                enemy.x,
                enemy.y,
                enemy.radius + 8.0,
                color,
            );
        }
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
        BulletKind::BossPetal => {
            add_diamond(points, colors, x, y, angle, radius, radius * 1.75, color);
        }
        BulletKind::BossStar => add_star(points, colors, x, y, angle, radius * 1.35, color),
        BulletKind::BossWave => add_ring(points, colors, x, y, radius, color),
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
    // Precomputed unit offsets (8 segments) - avoids per-bullet trig.
    const UNIT8: [(f32, f32); 8] = [
        (1.0, 0.0),
        (0.70710678, 0.70710678),
        (0.0, 1.0),
        (-0.70710678, 0.70710678),
        (-1.0, 0.0),
        (-0.70710678, -0.70710678),
        (0.0, -1.0),
        (0.70710678, -0.70710678),
    ];
    for segment in 0..8 {
        let (ax, ay) = UNIT8[segment];
        let (bx, by) = UNIT8[(segment + 1) % 8];
        points.push([x, y]);
        points.push([x + ax * radius, y + ay * radius]);
        points.push([x + bx * radius, y + by * radius]);
        colors.push(color);
    }
}

fn add_star(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    angle: f32,
    radius: f32,
    color: Color,
) {
    // Unit star vertices (36-degree steps, alternating r=1 / 0.45);
    // one sin/cos per bullet instead of ten.
    const UNIT_STAR: [(f32, f32); 10] = [
        (1.0, 0.0),
        (0.36405765, 0.26450336),
        (0.30901699, 0.95105652),
        (-0.13905765, 0.42797543),
        (-0.80901699, 0.58778525),
        (-0.45, 0.0),
        (-0.80901699, -0.58778525),
        (-0.13905765, -0.42797543),
        (0.30901699, -0.95105652),
        (0.36405765, -0.26450336),
    ];
    let (sin, cos) = angle.sin_cos();
    let mut vertices = [[0.0; 2]; 10];
    for (index, vertex) in vertices.iter_mut().enumerate() {
        let (ux, uy) = UNIT_STAR[index];
        *vertex = [
            x + (ux * cos - uy * sin) * radius,
            y + (ux * sin + uy * cos) * radius,
        ];
    }
    for index in 0..10 {
        points.push([x, y]);
        points.push(vertices[index]);
        points.push(vertices[(index + 1) % 10]);
        colors.push(color);
    }
}

fn add_ring(
    points: &mut Vec<[f32; 2]>,
    colors: &mut Vec<Color>,
    x: f32,
    y: f32,
    radius: f32,
    color: Color,
) {
    // Precomputed unit offsets (12 segments) - avoids per-bullet trig.
    const UNIT12: [(f32, f32); 12] = [
        (1.0, 0.0),
        (0.8660254, 0.5),
        (0.5, 0.8660254),
        (0.0, 1.0),
        (-0.5, 0.8660254),
        (-0.8660254, 0.5),
        (-1.0, 0.0),
        (-0.8660254, -0.5),
        (-0.5, -0.8660254),
        (0.0, -1.0),
        (0.5, -0.8660254),
        (0.8660254, -0.5),
    ];
    let segments = 12;
    let inner = (radius - 1.8).max(1.0);
    for segment in 0..segments {
        let (ax, ay) = UNIT12[segment];
        let (bx, by) = UNIT12[(segment + 1) % 12];
        let outer_a = [x + ax * radius, y + ay * radius];
        let outer_b = [x + bx * radius, y + by * radius];
        let inner_a = [x + ax * inner, y + ay * inner];
        let inner_b = [x + bx * inner, y + by * inner];
        points.extend_from_slice(&[outer_a, outer_b, inner_b, outer_a, inner_b, inner_a]);
        colors.push(color);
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
    let world: [[f32; 2]; 4] =
        local.map(|[lx, ly]| [x + lx * cos - ly * sin, y + lx * sin + ly * cos]);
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
    let world: [[f32; 2]; 4] =
        local.map(|[lx, ly]| [x + lx * cos - ly * sin, y + lx * sin + ly * cos]);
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
