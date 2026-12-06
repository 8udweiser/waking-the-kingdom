use crate::model::{DialogueLine, Language, Orb, STAGES, STORY_PAGES, Speaker, SpellKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKey {
    TitleTop,
    TitleMain,
    TitleSubtitle,
    EnterKingdom,
    HowToPlay,
    LanguageToggle,
    Score,
    StoryTitle,
    Begin,
    Continue,
    ChooseStage,
    ScoreWallet,
    Locked,
    Cleared,
    New,
    Best,
    ScoreShop,
    Controls,
    Balance,
    HealButton,
    PowerButton,
    SpButton,
    Back,
    MagicOrbs,
    Equipped,
    Select,
    Reserves,
    BackToStages,
    Pc,
    Touch,
    Focus,
    Orbs,
    Goal,
    PcInstructions,
    TouchInstructions,
    FocusInstructions,
    OrbInstructions,
    GoalInstructions,
    Fight,
    Power,
    Shot,
    Spell,
    Paused,
    Resume,
    SwapOrb,
    AbandonStage,
    StageCleared,
    StageFailed,
    ResultClearBody,
    ResultFailBody,
    Retry,
    Shop,
    StageSelect,
    EndingTitle,
    EndingBody,
    FinalScore,
    ReturnKingdom,
    Next,
    SpellCard,
    SafeLane,
    DialogueMovement,
    AutoAdvanceHint,
    Alice,
    SlowOn,
    BattleHint,
    SpecialReady,
    HealPurchased,
    HealMissing,
    PowerPurchased,
    PowerMissing,
    SpPurchased,
    SpMissing,
    OrbBoundTemplate,
    OrbPurchasedTemplate,
    OrbNeedsTemplate,
}

impl TextKey {
    pub const ALL: &'static [TextKey] = &[
        Self::TitleTop,
        Self::TitleMain,
        Self::TitleSubtitle,
        Self::EnterKingdom,
        Self::HowToPlay,
        Self::LanguageToggle,
        Self::Score,
        Self::StoryTitle,
        Self::Begin,
        Self::Continue,
        Self::ChooseStage,
        Self::ScoreWallet,
        Self::Locked,
        Self::Cleared,
        Self::New,
        Self::Best,
        Self::ScoreShop,
        Self::Controls,
        Self::Balance,
        Self::HealButton,
        Self::PowerButton,
        Self::SpButton,
        Self::Back,
        Self::MagicOrbs,
        Self::Equipped,
        Self::Select,
        Self::Reserves,
        Self::BackToStages,
        Self::Pc,
        Self::Touch,
        Self::Focus,
        Self::Orbs,
        Self::Goal,
        Self::PcInstructions,
        Self::TouchInstructions,
        Self::FocusInstructions,
        Self::OrbInstructions,
        Self::GoalInstructions,
        Self::Fight,
        Self::Power,
        Self::Shot,
        Self::Spell,
        Self::Paused,
        Self::Resume,
        Self::SwapOrb,
        Self::AbandonStage,
        Self::StageCleared,
        Self::StageFailed,
        Self::ResultClearBody,
        Self::ResultFailBody,
        Self::Retry,
        Self::Shop,
        Self::StageSelect,
        Self::EndingTitle,
        Self::EndingBody,
        Self::FinalScore,
        Self::ReturnKingdom,
        Self::Next,
        Self::SpellCard,
        Self::SafeLane,
        Self::DialogueMovement,
        Self::AutoAdvanceHint,
        Self::Alice,
        Self::SlowOn,
        Self::BattleHint,
        Self::SpecialReady,
        Self::HealPurchased,
        Self::HealMissing,
        Self::PowerPurchased,
        Self::PowerMissing,
        Self::SpPurchased,
        Self::SpMissing,
        Self::OrbBoundTemplate,
        Self::OrbPurchasedTemplate,
        Self::OrbNeedsTemplate,
    ];
}

fn pick<'a>(language: Language, japanese: &'a str, english: &'a str) -> &'a str {
    match language {
        Language::Japanese => japanese,
        Language::English => english,
    }
}

pub fn tr(language: Language, key: TextKey) -> &'static str {
    use TextKey::*;
    match key {
        TitleTop => pick(language, "目覚める", "WAKING THE"),
        TitleMain => pick(language, "王国", "KINGDOM"),
        TitleSubtitle => pick(
            language,
            "アリスと夢の弾幕オデッセイ",
            "A vertical dream-bullet odyssey",
        ),
        EnterKingdom => pick(language, "王国へ進む", "ENTER THE KINGDOM"),
        HowToPlay => pick(language, "遊び方", "HOW TO PLAY"),
        LanguageToggle => pick(language, "ENGLISH", "日本語"),
        Score => pick(language, "スコア", "SCORE"),
        StoryTitle => pick(language, "眠りについた王国", "THE KINGDOM IS ASLEEP"),
        Begin => pick(language, "はじめる", "BEGIN"),
        Continue => pick(language, "つづける", "CONTINUE"),
        ChooseStage => pick(language, "ステージ選択", "CHOOSE A STAGE"),
        ScoreWallet => pick(language, "所持スコア", "SCORE WALLET"),
        Locked => pick(language, "未解放", "LOCKED"),
        Cleared => pick(language, "クリア済み", "CLEARED"),
        New => pick(language, "NEW", "NEW"),
        Best => pick(language, "ベスト", "BEST"),
        ScoreShop => pick(language, "スコアショップ", "SCORE SHOP"),
        Controls => pick(language, "操作説明", "CONTROLS"),
        Balance => pick(language, "残高", "BALANCE"),
        HealButton => pick(language, "回復 +40 HP   800", "HEAL +40 HP   800"),
        PowerButton => pick(language, "火力 +1   1400", "POWER +1   1400"),
        SpButton => pick(language, "SP +60   1000", "SP +60   1000"),
        Back => pick(language, "戻る", "BACK"),
        MagicOrbs => pick(language, "魔法オーブ", "MAGIC ORBS"),
        Equipped => pick(language, "装備中", "EQUIPPED"),
        Select => pick(language, "選択", "SELECT"),
        Reserves => pick(
            language,
            "予備   回復 {}   火力 {}   SP {}",
            "RESERVES   HEAL {}   POWER {}   SP {}",
        ),
        BackToStages => pick(language, "ステージ選択へ", "BACK TO STAGES"),
        Pc => pick(language, "パソコン", "PC"),
        Touch => pick(language, "タッチ", "TOUCH"),
        Focus => pick(language, "低速", "FOCUS"),
        Orbs => pick(language, "オーブ", "ORBS"),
        Goal => pick(language, "目的", "GOAL"),
        PcInstructions => pick(
            language,
            "矢印キーで移動。Zでショット、Xでスペル。Shiftを押すと低速移動。",
            "Arrow keys move. Z fires. X casts the trump-card storm. Hold Shift to focus.",
        ),
        TouchInstructions => pick(
            language,
            "画面をドラッグして移動・射撃。低速・ショット・スペルの各ボタンも使えます。",
            "Drag anywhere on the field to move and fire. Use the FOCUS, SHOT and SPELL buttons.",
        ),
        FocusInstructions => pick(
            language,
            "低速中は当たり判定を表示し、弾を絞ります。被弾後は60フレーム無敵です。",
            "Focus slows Alice, reveals the hitbox, and narrows her shots. You are invulnerable for 60 frames after a hit.",
        ),
        OrbInstructions => pick(
            language,
            "ショップでオーブを購入・装備。強い魔法ほどSPの充填が遅くなります。",
            "Buy or bind an orb in the score shop. Stronger magic fills SP more slowly.",
        ),
        GoalInstructions => pick(
            language,
            "4つのステージをクリアしてアリス・ゼロを解放。クリア済み面は再挑戦できます。",
            "Clear four stages to unlock Alice Zero. Cleared stages can always be replayed.",
        ),
        Fight => pick(language, "戦闘開始！", "FIGHT!"),
        Power => pick(language, "火力", "POWER"),
        Shot => pick(language, "ショット", "SHOT"),
        Spell => pick(language, "スペル", "SPELL"),
        Paused => pick(language, "一時停止", "PAUSED"),
        Resume => pick(language, "再開", "RESUME"),
        SwapOrb => pick(language, "オーブ交換", "SWAP ORB"),
        AbandonStage => pick(language, "ステージをやめる", "ABANDON STAGE"),
        StageCleared => pick(language, "ステージクリア", "STAGE CLEARED"),
        StageFailed => pick(language, "カードは散った", "THE CARD FALLS"),
        ResultClearBody => pick(
            language,
            "王国が勝利を記憶しました。獲得スコアをショップで使えます。",
            "The kingdom remembers this victory. Your score is ready to spend.",
        ),
        ResultFailBody => pick(
            language,
            "アリスは倒れましたが、魔法は失われていません。オーブを変えて再挑戦しましょう。",
            "Alice fell, but the spell was not lost. Replay the stage and try a different orb.",
        ),
        Retry => pick(language, "リトライ", "RETRY"),
        Shop => pick(language, "ショップ", "SHOP"),
        StageSelect => pick(language, "ステージ選択", "STAGE SELECT"),
        EndingTitle => pick(language, "王国は目覚める", "THE KINGDOM WAKES"),
        EndingBody => pick(
            language,
            "アリス・ゼロが静寂に包まれ、銀の鐘が鳴る。眠っていた宮廷は名前を思い出し、輝く朝が王国を包みます。",
            "Alice Zero falls silent. The silver bell rings, and every sleeping court remembers its name. For one bright morning, the kingdom is yours.",
        ),
        FinalScore => pick(language, "最終スコア", "FINAL SCORE"),
        ReturnKingdom => pick(language, "王国へ戻る", "RETURN TO THE KINGDOM"),
        Next => pick(language, "次へ", "NEXT"),
        SpellCard => pick(language, "スペルカード", "SPELL CARD"),
        SafeLane => pick(language, "安全帯", "SAFE LANE"),
        DialogueMovement => pick(
            language,
            "会話中も移動・回避できます。赤い予兆線に注意！",
            "Keep moving during dialogue. Watch the red firing line!",
        ),
        AutoAdvanceHint => pick(
            language,
            "ショット長押しで会話を自動送り",
            "Hold SHOT to auto-advance dialogue",
        ),
        Alice => pick(language, "アリス", "Alice"),
        SlowOn => pick(language, "低速中", "SLOW"),
        BattleHint => pick(
            language,
            "低速は押し続けて移動 / X・SPELLで必殺",
            "Hold SLOW to move precisely / X or SPELL for your barrage",
        ),
        SpecialReady => pick(language, "必殺 OK", "SPELL READY"),
        HealPurchased => pick(
            language,
            "回復予備 +1（最大40 HP）",
            "Healing reserve +1 (up to 40 HP)",
        ),
        HealMissing => pick(
            language,
            "回復予備に必要なスコアが足りません",
            "Not enough score for a healing reserve",
        ),
        PowerPurchased => pick(language, "火力予備 +1", "Power reserve +1"),
        PowerMissing => pick(
            language,
            "火力予備に必要なスコアが足りません",
            "Not enough score for Power",
        ),
        SpPurchased => pick(
            language,
            "SP予備 +1（開始SP +60）",
            "SP reserve +1 (60 starting SP)",
        ),
        SpMissing => pick(
            language,
            "SP予備に必要なスコアが足りません",
            "Not enough score for SP",
        ),
        OrbBoundTemplate => pick(language, "{}を杖にセットしました", "{} bound to the staff"),
        OrbPurchasedTemplate => pick(
            language,
            "{}を購入して装備しました",
            "{} purchased and bound",
        ),
        OrbNeedsTemplate => pick(language, "{}には{}スコア必要です", "{} needs {} score"),
    }
}

pub fn orb_name(language: Language, orb: Orb) -> &'static str {
    if language == Language::English {
        return orb.name();
    }
    match orb {
        Orb::AzureRose => "蒼の薔薇",
        Orb::ChronoGear => "時計歯車",
        Orb::MirrorPrism => "鏡のプリズム",
        Orb::CrimsonCrown => "真紅の王冠",
    }
}

pub fn orb_short_name(language: Language, orb: Orb) -> &'static str {
    if language == Language::English {
        return orb.short_name();
    }
    match orb {
        Orb::AzureRose => "薔薇",
        Orb::ChronoGear => "歯車",
        Orb::MirrorPrism => "鏡",
        Orb::CrimsonCrown => "王冠",
    }
}

pub fn orb_description(language: Language, orb: Orb) -> &'static str {
    if language == Language::English {
        return orb.description();
    }
    match orb {
        Orb::AzureRose => "バランスの良い花弁。SP充填が速い。",
        Orb::ChronoGear => "狙い撃つ時計弾。安定した充填。",
        Orb::MirrorPrism => "鋭い集中射撃。充填は遅め。",
        Orb::CrimsonCrown => "重い王家の砲火。充填は最も遅い。",
    }
}

const STAGE_TITLES_JA: [&str; 5] = [
    "ティーガーデン",
    "カード・クロックワーク",
    "ミラー・ライブラリ",
    "クイーン・パレス",
    "ワンダーランドの深淵",
];
const STAGE_SUBTITLES_JA: [&str; 5] = [
    "午後の時計が止まらない庭園",
    "歯車で回る真夜中のトランプ",
    "映るたびに秘密を変える書庫",
    "落ちるカードに記された王命",
    "鏡の向こうで規則は終わる",
];
const BOSS_NAMES_JA: [&str; 5] = [
    "帽子屋の令嬢 ルナ",
    "時計守 クロノア",
    "チェシャ公爵夫人 シャノワール",
    "ハートの女王 ルージュ",
    "アリス・ゼロ",
];

pub fn stage_title(language: Language, stage: usize) -> &'static str {
    let index = stage.min(STAGES.len() - 1);
    pick(language, STAGE_TITLES_JA[index], STAGES[index].title)
}

pub fn stage_subtitle(language: Language, stage: usize) -> &'static str {
    let index = stage.min(STAGES.len() - 1);
    pick(language, STAGE_SUBTITLES_JA[index], STAGES[index].subtitle)
}

pub fn boss_name(language: Language, stage: usize) -> &'static str {
    let index = stage.min(STAGES.len() - 1);
    pick(language, BOSS_NAMES_JA[index], STAGES[index].boss_name)
}

const fn boss_line(japanese: &'static str, english: &'static str) -> DialogueLine {
    DialogueLine {
        speaker: Speaker::Boss,
        japanese,
        english,
        triggers_ambush: false,
    }
}
const fn alice_line(japanese: &'static str, english: &'static str) -> DialogueLine {
    DialogueLine {
        speaker: Speaker::Alice,
        japanese,
        english,
        triggers_ambush: false,
    }
}
const fn angry_boss_line(japanese: &'static str, english: &'static str) -> DialogueLine {
    DialogueLine {
        speaker: Speaker::Boss,
        japanese,
        english,
        triggers_ambush: true,
    }
}

const DIALOGUE_STAGE_0: &[DialogueLine] = &[
    boss_line(
        "ようこそ、小さな夢想家。お茶の支度も、遊びの支度もできているわ。",
        "Welcome, little dreamer. Tea and our little game are both ready.",
    ),
    alice_line(
        "遊びじゃないわ。王国を目覚めさせるために来たの。",
        "This is not a game to me. I came to wake the kingdom.",
    ),
    boss_line(
        "まあ、堅いことを言うのね。一杯だけ付き合ってくれてもいいでしょう？",
        "How serious. Could you not stay for just one cup?",
    ),
    alice_line(
        "お茶なら、あなたの魔法を止めてからにするわ。",
        "I will have tea after I stop your magic.",
    ),
    angry_boss_line(
        "生意気ね……！　その答えは、カードに聞いてもらうわ！",
        "Such impudence! Let the cards answer your refusal!",
    ),
    alice_line(
        "その不意打ちこそ、あなたの負けを急かすだけよ。",
        "That cheap shot only brings your defeat closer.",
    ),
];
const DIALOGUE_STAGE_1: &[DialogueLine] = &[
    boss_line(
        "チックタック。あなたの勇気は12秒早すぎるわ。",
        "Tick-tock. Your courage is twelve seconds early.",
    ),
    alice_line(
        "遅刻じゃないわ。あなたの時計を直しに来たの。",
        "I am not late. I came to correct your clock.",
    ),
    boss_line(
        "私の時計に狂いはない。例外も認めないわよ。",
        "My clock is never wrong, and I allow no exceptions.",
    ),
    alice_line(
        "止まった時計に、誰の明日も閉じ込めさせない。",
        "No clock gets to imprison anyone's tomorrow.",
    ),
    angry_boss_line(
        "その一秒、誤りとして削除してあげる……！　食らいなさい！",
        "I shall delete that second as an error! Take this!",
    ),
    alice_line(
        "次の一秒は、私が取り戻してみせる。",
        "I will take back the next second myself.",
    ),
];
const DIALOGUE_STAGE_2: &[DialogueLine] = &[
    boss_line(
        "笑って、主人公さん。書庫は美しい反射が大好きなの。",
        "Smile, heroine. The library adores a pretty reflection.",
    ),
    alice_line(
        "鏡に映る私より、本物の私を見てほしいわ。",
        "Look at the real me, not just my reflection.",
    ),
    boss_line(
        "本物？　あなたの強がりまで映したら、どちらが本物かしら。",
        "The real you? If I reflect that bravado, which one is real?",
    ),
    alice_line(
        "どちらも私よ。でも、あなたの魔法を止めるのはこっちの私。",
        "Both are me. But I am the one stopping your magic.",
    ),
    angry_boss_line(
        "つまらない答えね……！　笑いなさいって言ったでしょう！",
        "What a dull answer! I told you to smile!",
    ),
    alice_line(
        "勝ったあとなら、いくらでも笑ってあげる。",
        "I will smile as much as you like after I win.",
    ),
];
const DIALOGUE_STAGE_3: &[DialogueLine] = &[
    boss_line(
        "迷いも、疑いも、首を刎ねなさい！　これは王命よ。",
        "Off with your doubts! This is a royal command.",
    ),
    alice_line(
        "誰にも私の心を刎ねることはできないわ。",
        "No one can behead my heart or my resolve.",
    ),
    boss_line(
        "女王に逆らうつもり？　宮廷の採点は厳しいわよ。",
        "Defying your queen? The court grades harshly.",
    ),
    alice_line(
        "間違った王命なら、進んで逆らうわ。",
        "I will gladly defy a command that is wrong.",
    ),
    angry_boss_line(
        "反逆者ね……！　その首、魔法ごと刎ねてあげる！",
        "Traitor! I shall behead you and your magic!",
    ),
    alice_line(
        "女王の怯えに、私の心までは切り落とせない。",
        "A fearful queen cannot cut away my heart.",
    ),
];
const DIALOGUE_STAGE_4: &[DialogueLine] = &[
    boss_line(
        "ここは、すべての結末が保管された場所よ。",
        "This is where every ending is stored.",
    ),
    alice_line(
        "だから来たの。結末を、みんなの明日に書き換えるために。",
        "Then I came to rewrite those endings into everyone's tomorrow.",
    ),
    boss_line(
        "私は物語の後に残るゼロ。あなたは、物語の誤り。",
        "I am the zero after the story. You are its error.",
    ),
    alice_line(
        "誤りじゃない。あなたが忘れようとした、もう一人のアリスよ。",
        "I am no error. I am the Alice you tried to forget.",
    ),
    angry_boss_line(
        "その名前を口にするな……！　物語ごと消えてしまえ！",
        "Do not speak that name! Vanish with the whole story!",
    ),
    alice_line(
        "私は消えない。あなたも一人のままにはしない。",
        "I will not vanish, and I will not leave you alone either.",
    ),
];
const DIALOGUE_SCRIPTS: [&[DialogueLine]; 5] = [
    DIALOGUE_STAGE_0,
    DIALOGUE_STAGE_1,
    DIALOGUE_STAGE_2,
    DIALOGUE_STAGE_3,
    DIALOGUE_STAGE_4,
];

pub fn dialogue_script(language: Language, stage: usize) -> &'static [DialogueLine] {
    let _ = language;
    DIALOGUE_SCRIPTS[stage.min(DIALOGUE_SCRIPTS.len() - 1)]
}

pub fn player_hit_anger(language: Language, stage: usize, repeated: bool) -> &'static str {
    const FIRST_JA: [&str; 5] = [
        "今のは何かしら！？　お茶会の礼儀を教えてあげる！",
        "私に撃ったわね！？　その一秒を消してあげる！",
        "ずるいじゃない！？　鏡の中まで怒りが見えるわ！",
        "女王に撃つとは何者！？　ただでは置かないわ！",
        "痛みは……久しいわ。だが、消えるのはあなたよ。",
    ];
    const FIRST_EN: [&str; 5] = [
        "How dare you! Let me teach you tea-party manners!",
        "You shot me! I shall erase that second!",
        "How unfair! Even the mirror can see my anger!",
        "You fired at your queen! You shall pay for that!",
        "Pain... How novel. But you will be the one to vanish.",
    ];
    const REPEAT_JA: [&str; 5] = [
        "まだ続けるのね！　本当に頭に来たわ！",
        "また撃ったわね！　時を戻しても許さない！",
        "その手、何度も使うなんて……消えて！",
        "反逆はその程度！？　次は外さないわ！",
        "何度痛めつけても、私は零にはならない。",
    ];
    const REPEAT_EN: [&str; 5] = [
        "Again? Now I am truly furious!",
        "You fired again! No rewind will save you!",
        "That trick again? Vanish already!",
        "Another rebellion? I shall not miss this time!",
        "Strike me again and again; I shall never be zeroed out.",
    ];
    let index = stage.min(STAGES.len() - 1);
    match (language, repeated) {
        (Language::Japanese, false) => FIRST_JA[index],
        (Language::English, false) => FIRST_EN[index],
        (Language::Japanese, true) => REPEAT_JA[index],
        (Language::English, true) => REPEAT_EN[index],
    }
}

const STORY_JA: [&str; 4] = [
    "銀の鐘の下で王国は眠りについた。アリスが時計を開くと、魔法はカードになり、カードは約束になった。",
    "青いセーラー服と赤いリボン、母の星の杖を手に、アリスは真夜中前に宮廷を起こすためお茶の庭園を進む。",
    "4人の奇妙な淑女が王国の時間を守っている。その先の深淵では、忘れられたアリス・ゼロが最後の決闘を待つ。",
    "回復の雫を使い、スコアで力を得て、魔法オーブを杖に宿そう。トランプの嵐は、充填さえ間に合えば最強の魔法。",
];

pub fn story_pages(language: Language) -> &'static [&'static str] {
    match language {
        Language::Japanese => &STORY_JA,
        Language::English => &STORY_PAGES,
    }
}

pub fn spell_name(language: Language, spell: SpellKind) -> &'static str {
    use SpellKind::*;
    match spell {
        TeaWaltzRing => pick(language, "午後の輪舞「ティー・ワルツ」", "Tea Waltz Ring"),
        SugarCrossSpiral => pick(language, "角砂糖「二重螺旋のお茶会」", "Sugar Cross Spiral"),
        ClockworkPendulum => pick(language, "時計仕掛け「振り子の秒針」", "Clockwork Pendulum"),
        TwelveHourNeedle => pick(language, "十二時「針撃の刻限」", "Twelve Hour Needle"),
        MirrorCorridor => pick(language, "鏡界「対称回廊」", "Mirror Corridor"),
        CheshireCrescent => pick(language, "笑猫「三日月の微笑」", "Cheshire Crescent"),
        CrimsonCurtain => pick(language, "真紅「トランプの天幕」", "Crimson Curtain"),
        RoyalGuillotine => pick(language, "女王「断頭台の王命」", "Royal Guillotine"),
        AbyssKaleidoscope => pick(language, "深淵「万華鏡の零式」", "Abyss Kaleidoscope"),
        ZeroRulebookStorm => pick(language, "零「法則崩壊の嵐」", "Zero Rulebook Storm"),
    }
}

pub fn spell_finisher(language: Language, spell: SpellKind) -> &'static str {
    use SpellKind::*;
    match spell {
        TeaWaltzRing => pick(
            language,
            "お茶の時間は、まだ終わらないわ！",
            "Tea time has only just begun!",
        ),
        SugarCrossSpiral => pick(
            language,
            "砂糖も弾も、溶けるまで踊りなさい！",
            "Dance until sugar and spells dissolve!",
        ),
        ClockworkPendulum => pick(
            language,
            "次の一秒も、私のものよ。",
            "Your next second belongs to me.",
        ),
        TwelveHourNeedle => pick(
            language,
            "刻限だわ。例外は認めない！",
            "Time is up. No exceptions!",
        ),
        MirrorCorridor => pick(
            language,
            "逃げたのは、どちらのあなたかしら？",
            "Which reflection was trying to escape?",
        ),
        CheshireCrescent => pick(
            language,
            "いい笑顔ね。次はもっと見せて？",
            "A lovely smile. Show me another!",
        ),
        CrimsonCurtain => pick(
            language,
            "その通路も、女王の慈悲よ！",
            "That corridor exists by royal mercy!",
        ),
        RoyalGuillotine => pick(
            language,
            "王命は絶対。でも、まだ遊べるわね。",
            "The crown is absolute. But we can play longer.",
        ),
        AbyssKaleidoscope => pick(
            language,
            "綺麗でしょう。零は何も残さないのにね。",
            "Beautiful, isn't it? Yet zero leaves nothing.",
        ),
        ZeroRulebookStorm => pick(
            language,
            "規則が残っているうちは、まだ終わらない。",
            "While one rule remains, this is not over.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_static_text_is_available_in_both_languages() {
        for language in [Language::Japanese, Language::English] {
            for key in TextKey::ALL {
                assert!(!tr(language, *key).trim().is_empty(), "{key:?}");
            }
            for stage in 0..STAGES.len() {
                assert!(!stage_title(language, stage).is_empty());
                assert!(!stage_subtitle(language, stage).is_empty());
                assert!(!boss_name(language, stage).is_empty());
                let script = dialogue_script(language, stage);
                assert_eq!(script.len(), 6);
                assert_eq!(script.iter().filter(|line| line.triggers_ambush).count(), 1);
                assert!(script.iter().all(|line| !line.text(language).is_empty()));
            }
            for spell in SpellKind::ALL {
                assert!(!spell_name(language, spell).is_empty());
                assert!(!spell_finisher(language, spell).is_empty());
            }
            assert_eq!(story_pages(language).len(), 4);
        }
    }
}
