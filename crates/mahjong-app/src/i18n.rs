use mahjong_ai::Difficulty;
use mahjong_core::{ClaimOption, Suit, TileKind, Wind};

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Fr,
    Zh,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Fr, Lang::Zh];

    pub const fn code(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Fr => "FR",
            Lang::Zh => "中文",
        }
    }
}

pub fn app_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "CHINESE MAHJONG",
        Lang::Fr => "MAHJONG CHINOIS",
        Lang::Zh => "中国麻将",
    }
}

pub fn app_subtitle(l: Lang) -> &'static str {
    match l {
        Lang::En => "4-Player Traditional Rules • Rust & Rune",
        Lang::Fr => "Règles traditionnelles à 4 joueurs • Rust & Rune",
        Lang::Zh => "四人传统规则 • Rust & Rune",
    }
}

pub fn opt_flowers(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "144 Tiles (Flowers On)",
        (Lang::En, false) => "136 Tiles (No Flowers)",
        (Lang::Fr, true) => "144 tuiles (Fleurs activées)",
        (Lang::Fr, false) => "136 tuiles (Sans fleurs)",
        (Lang::Zh, true) => "144张（含花牌）",
        (Lang::Zh, false) => "136张（无花牌）",
    }
}

pub fn opt_min_fan(l: Lang, min_fan: u32) -> &'static str {
    match (l, min_fan == 0) {
        (Lang::En, true) => "Min Fan: 0 (Casual)",
        (Lang::En, false) => "Min Fan: 8 (Official)",
        (Lang::Fr, true) => "Fan min : 0 (Libre)",
        (Lang::Fr, false) => "Fan min : 8 (Officiel)",
        (Lang::Zh, true) => "起和番：0番（休闲）",
        (Lang::Zh, false) => "起和番：8番（国标）",
    }
}

pub fn opt_guo_shui(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "Guo Shui: On",
        (Lang::En, false) => "Guo Shui: Off",
        (Lang::Fr, true) => "Guo Shui : Activé",
        (Lang::Fr, false) => "Guo Shui : Désactivé",
        (Lang::Zh, true) => "过水：开",
        (Lang::Zh, false) => "过水：关",
    }
}

pub fn opt_robbing_kong(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "Robbing Kong: On",
        (Lang::En, false) => "Robbing Kong: Off",
        (Lang::Fr, true) => "Vol de kong : Activé",
        (Lang::Fr, false) => "Vol de kong : Désactivé",
        (Lang::Zh, true) => "抢杠：开",
        (Lang::Zh, false) => "抢杠：关",
    }
}

pub fn opt_ai(l: Lang, d: Difficulty) -> &'static str {
    match (l, d) {
        (Lang::En, Difficulty::Easy) => "AI: Easy",
        (Lang::En, Difficulty::Standard) => "AI: Standard",
        (Lang::Fr, Difficulty::Easy) => "IA : Facile",
        (Lang::Fr, Difficulty::Standard) => "IA : Standard",
        (Lang::Zh, Difficulty::Easy) => "电脑：简单",
        (Lang::Zh, Difficulty::Standard) => "电脑：标准",
    }
}

pub fn opt_setup(l: Lang, quick: bool) -> &'static str {
    match (l, quick) {
        (Lang::En, true) => "Setup: Quick Deal",
        (Lang::En, false) => "Setup: Dice Rolls",
        (Lang::Fr, true) => "Départ : Distribution rapide",
        (Lang::Fr, false) => "Départ : Lancer de dés",
        (Lang::Zh, true) => "开局：快速发牌",
        (Lang::Zh, false) => "开局：掷骰定庄",
    }
}

pub fn opt_hints(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "Wait Hints: On",
        (Lang::En, false) => "Wait Hints: Off",
        (Lang::Fr, true) => "Indices d'attente : Oui",
        (Lang::Fr, false) => "Indices d'attente : Non",
        (Lang::Zh, true) => "听牌提示：开",
        (Lang::Zh, false) => "听牌提示：关",
    }
}

pub fn opt_indices(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "Corner Labels: On",
        (Lang::En, false) => "Corner Labels: Off",
        (Lang::Fr, true) => "Repères d'angle : Oui",
        (Lang::Fr, false) => "Repères d'angle : Non",
        (Lang::Zh, true) => "角标显示：开",
        (Lang::Zh, false) => "角标显示：关",
    }
}

pub fn opt_music(l: Lang, on: bool) -> &'static str {
    match (l, on) {
        (Lang::En, true) => "Background Music: On",
        (Lang::En, false) => "Background Music: Off",
        (Lang::Fr, true) => "Musique de fond : Activée",
        (Lang::Fr, false) => "Musique de fond : Désactivée",
        (Lang::Zh, true) => "背景音乐：开",
        (Lang::Zh, false) => "背景音乐：关",
    }
}

pub fn btn_start_match(l: Lang) -> &'static str {
    match l {
        Lang::En => "Start Match",
        Lang::Fr => "Nouvelle partie",
        Lang::Zh => "开始对局",
    }
}

pub fn btn_rules(l: Lang) -> &'static str {
    match l {
        Lang::En => "Rules & Scoring",
        Lang::Fr => "Règles et score",
        Lang::Zh => "规则与番表",
    }
}

pub fn btn_guide(l: Lang) -> &'static str {
    match l {
        Lang::En => "Guide",
        Lang::Fr => "Guide",
        Lang::Zh => "规则",
    }
}

pub fn btn_menu(l: Lang) -> &'static str {
    match l {
        Lang::En => "Menu",
        Lang::Fr => "Menu",
        Lang::Zh => "菜单",
    }
}

pub fn btn_close(l: Lang) -> &'static str {
    match l {
        Lang::En => "Close",
        Lang::Fr => "Fermer",
        Lang::Zh => "关闭",
    }
}

pub fn btn_about(l: Lang) -> &'static str {
    match l {
        Lang::En => "About",
        Lang::Fr => "À propos",
        Lang::Zh => "关于",
    }
}

pub fn btn_exit_game(l: Lang) -> &'static str {
    match l {
        Lang::En => "Exit Game",
        Lang::Fr => "Quitter le jeu",
        Lang::Zh => "退出游戏",
    }
}

pub fn about_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "About Chinese Mahjong",
        Lang::Fr => "À propos du Mahjong chinois",
        Lang::Zh => "关于中国麻将",
    }
}

pub fn about_version(l: Lang, version: &str) -> String {
    match l {
        Lang::En => format!("Version {version}"),
        Lang::Fr => format!("Version {version}"),
        Lang::Zh => format!("版本 {version}"),
    }
}

pub fn about_author(l: Lang, authors: &str) -> String {
    match l {
        Lang::En => format!("Created by {authors}"),
        Lang::Fr => format!("Créé par {authors}"),
        Lang::Zh => format!("作者：{authors}"),
    }
}

pub fn about_license(l: Lang) -> &'static str {
    match l {
        Lang::En => "Licensed under the MIT License",
        Lang::Fr => "Sous licence MIT",
        Lang::Zh => "MIT 许可证",
    }
}

pub fn btn_sort(l: Lang) -> &'static str {
    match l {
        Lang::En => "Sort Hand",
        Lang::Fr => "Trier la main",
        Lang::Zh => "理牌",
    }
}

pub fn btn_pass(l: Lang) -> &'static str {
    match l {
        Lang::En => "Pass",
        Lang::Fr => "Passer",
        Lang::Zh => "过",
    }
}

pub fn btn_next_hand(l: Lang) -> &'static str {
    match l {
        Lang::En => "Next Hand",
        Lang::Fr => "Manche suivante",
        Lang::Zh => "下一局",
    }
}

pub fn btn_rematch(l: Lang) -> &'static str {
    match l {
        Lang::En => "New Match",
        Lang::Fr => "Rejouer",
        Lang::Zh => "再来一局",
    }
}

pub fn btn_skip_deal(l: Lang) -> &'static str {
    match l {
        Lang::En => "Skip & Deal",
        Lang::Fr => "Passer et distribuer",
        Lang::Zh => "跳过并开局",
    }
}

pub fn btn_discard_selected(l: Lang) -> &'static str {
    match l {
        Lang::En => "Discard Selected",
        Lang::Fr => "Défausser la sélection",
        Lang::Zh => "打出选中牌",
    }
}

pub fn btn_tsumo(l: Lang) -> &'static str {
    match l {
        Lang::En => "Mahjong (Self-Draw) 和!",
        Lang::Fr => "Mahjong (Autopiochage) 和 !",
        Lang::Zh => "自摸和牌！",
    }
}

pub fn btn_roll_dealer(l: Lang) -> &'static str {
    match l {
        Lang::En => "Roll Dice for Dealer (East)",
        Lang::Fr => "Lancer les dés (Donneur Est)",
        Lang::Zh => "掷骰定庄（东）",
    }
}

pub fn btn_dealer_roll(l: Lang) -> &'static str {
    match l {
        Lang::En => "Dealer Roll (Choose Wall Side)",
        Lang::Fr => "Jet du donneur (Choisir le mur)",
        Lang::Zh => "庄家掷骰（选牌墙）",
    }
}

pub fn btn_breaker_roll(l: Lang, seat_name: &str) -> String {
    match l {
        Lang::En => format!("{seat_name} Roll (Break Wall)"),
        Lang::Fr => format!("Jet de {seat_name} (Ouvrir le mur)"),
        Lang::Zh => format!("{seat_name} 掷骰（开牌）"),
    }
}

pub fn btn_self_kong(l: Lang, code: &str) -> String {
    match l {
        Lang::En => format!("Concealed Kong ({code})"),
        Lang::Fr => format!("Kong caché ({code})"),
        Lang::Zh => format!("暗杠 ({code})"),
    }
}

pub fn btn_added_kong(l: Lang, code: &str) -> String {
    match l {
        Lang::En => format!("Added Kong ({code})"),
        Lang::Fr => format!("Kong ajouté ({code})"),
        Lang::Zh => format!("加杠 ({code})"),
    }
}

pub fn msg_rob_kong(l: Lang) -> &'static str {
    match l {
        Lang::En => "Robbing the Kong? Claim the tile to win.",
        Lang::Fr => "Voler le kong ? Réclamez la tuile pour gagner.",
        Lang::Zh => "抢杠？可选择和牌。",
    }
}

pub fn claim_prefix(l: Lang) -> &'static str {
    match l {
        Lang::En => "Claim:",
        Lang::Fr => "Réclamer :",
        Lang::Zh => "碰/吃/杠：",
    }
}

pub fn claim_label(l: Lang, opt: ClaimOption, kind: TileKind) -> String {
    match (l, opt) {
        (Lang::En, ClaimOption::Mahjong) => "Mahjong 和!".into(),
        (Lang::Fr, ClaimOption::Mahjong) => "Mahjong 和 !".into(),
        (Lang::Zh, ClaimOption::Mahjong) => "和牌！".into(),
        (Lang::En, ClaimOption::ExposedKong) => "Kong 杠".into(),
        (Lang::Fr, ClaimOption::ExposedKong) => "Kong 杠".into(),
        (Lang::Zh, ClaimOption::ExposedKong) => "明杠".into(),
        (Lang::En, ClaimOption::Pung) => "Pung 碰".into(),
        (Lang::Fr, ClaimOption::Pung) => "Pung 碰".into(),
        (Lang::Zh, ClaimOption::Pung) => "碰".into(),
        (_, ClaimOption::Chow { start }) => {
            let s = kind.suit().map(|s| suit_name(l, s)).unwrap_or("");
            match l {
                Lang::En => format!("Chow {}-{}-{} {s}", start, start + 1, start + 2),
                Lang::Fr => format!("Chow {}-{}-{} {s}", start, start + 1, start + 2),
                Lang::Zh => format!("吃 {}-{}-{} {s}", start, start + 1, start + 2),
            }
        }
    }
}

pub fn wind_name(l: Lang, w: Wind) -> &'static str {
    match (l, w) {
        (Lang::En, Wind::East) => "East",
        (Lang::En, Wind::South) => "South",
        (Lang::En, Wind::West) => "West",
        (Lang::En, Wind::North) => "North",
        (Lang::Fr, Wind::East) => "Est",
        (Lang::Fr, Wind::South) => "Sud",
        (Lang::Fr, Wind::West) => "Ouest",
        (Lang::Fr, Wind::North) => "Nord",
        (Lang::Zh, Wind::East) => "东",
        (Lang::Zh, Wind::South) => "南",
        (Lang::Zh, Wind::West) => "西",
        (Lang::Zh, Wind::North) => "北",
    }
}

pub fn suit_name(l: Lang, s: Suit) -> &'static str {
    match (l, s) {
        (Lang::En, Suit::Circles) => "Dots",
        (Lang::En, Suit::Bamboos) => "Bams",
        (Lang::En, Suit::Characters) => "Craks",
        (Lang::Fr, Suit::Circles) => "Cercles",
        (Lang::Fr, Suit::Bamboos) => "Bambous",
        (Lang::Fr, Suit::Characters) => "Caractères",
        (Lang::Zh, Suit::Circles) => "筒",
        (Lang::Zh, Suit::Bamboos) => "索",
        (Lang::Zh, Suit::Characters) => "万",
    }
}

pub fn tile_name(l: Lang, kind: TileKind) -> String {
    match l {
        Lang::En => kind.label_en().into(),
        Lang::Fr => match kind {
            TileKind::Suit { suit, rank } => format!("{rank} {}", suit_name(l, suit)),
            TileKind::Wind(w) => format!("Vent {}", wind_name(l, w)),
            TileKind::Dragon(d) => match d {
                mahjong_core::Dragon::Red => "Dragon Rouge".into(),
                mahjong_core::Dragon::Green => "Dragon Vert".into(),
                mahjong_core::Dragon::White => "Dragon Blanc".into(),
            },
            TileKind::Flower(n) => format!("Fleur {n}"),
            TileKind::Season(n) => format!("Saison {n}"),
        },
        Lang::Zh => match kind {
            TileKind::Suit { suit, rank } => format!("{rank}{}", suit.zh()),
            TileKind::Wind(w) => format!("{}风", w.zh()),
            TileKind::Dragon(d) => d.zh().into(),
            TileKind::Flower(n) => format!("花{n}({})", kind.zh_char()),
            TileKind::Season(n) => format!("季{n}({})", kind.zh_char()),
        },
    }
}

pub fn dealer_badge(l: Lang) -> &'static str {
    match l {
        Lang::En => "DEALER",
        Lang::Fr => "DONNEUR",
        Lang::Zh => "庄",
    }
}

pub fn pts_unit(l: Lang) -> &'static str {
    match l {
        Lang::En => "pts",
        Lang::Fr => "pts",
        Lang::Zh => "分",
    }
}

pub fn round_header(l: Lang, wind: Wind, hand_number: u32) -> String {
    match l {
        Lang::En => format!(
            "Round {} {} • Hand #{hand_number}",
            wind.zh(),
            wind_name(l, wind)
        ),
        Lang::Fr => format!(
            "Tour {} {} • Manche #{hand_number}",
            wind.zh(),
            wind_name(l, wind)
        ),
        Lang::Zh => format!("{}风圈 • 第{hand_number}局", wind.zh()),
    }
}

pub fn round_hub_label(l: Lang, wind: Wind) -> String {
    match l {
        Lang::En => format!("{} Round", wind_name(l, wind)),
        Lang::Fr => format!("Tour {}", wind_name(l, wind)),
        Lang::Zh => format!("{}风圈", wind.zh()),
    }
}

pub fn wall_label(l: Lang, live: usize, total: usize) -> String {
    match l {
        Lang::En => format!("Wall: {live} / {total}"),
        Lang::Fr => format!("Mur : {live} / {total}"),
        Lang::Zh => format!("牌墙：{live} / {total}"),
    }
}

pub fn dice_label(l: Lang, wind: Wind, a: u8, b: u8) -> String {
    match l {
        Lang::En => format!("{} dice: {a}+{b}={}", wind.short(), a + b),
        Lang::Fr => format!("Dés {} : {a}+{b}={}", wind_name(l, wind), a + b),
        Lang::Zh => format!("{} 骰子：{a}+{b}={}", wind.zh(), a + b),
    }
}

pub fn dice_none(l: Lang) -> &'static str {
    match l {
        Lang::En => "Dice: —",
        Lang::Fr => "Dés : —",
        Lang::Zh => "骰子：—",
    }
}

pub fn discards_label(l: Lang, wind: Wind) -> String {
    match l {
        Lang::En => format!("{} discards", wind.short()),
        Lang::Fr => format!("Défausse {}", wind_name(l, wind)),
        Lang::Zh => format!("{} 弃牌", wind.zh()),
    }
}

pub fn seat_name(l: Lang, is_human: bool, seat_idx: u8, wind: Wind) -> String {
    if is_human {
        match l {
            Lang::En => format!("You ({} {})", wind.zh(), wind_name(l, wind)),
            Lang::Fr => format!("Vous ({} {})", wind.zh(), wind_name(l, wind)),
            Lang::Zh => format!("你（{}）", wind.zh()),
        }
    } else {
        match l {
            Lang::En => format!("AI {seat_idx} ({} {})", wind.zh(), wind_name(l, wind)),
            Lang::Fr => format!("IA {seat_idx} ({} {})", wind.zh(), wind_name(l, wind)),
            Lang::Zh => format!("电脑{seat_idx}（{}）", wind.zh()),
        }
    }
}

pub fn tenpai_label(l: Lang, waits: &str) -> String {
    match l {
        Lang::En => format!("Tenpai waits: {waits}"),
        Lang::Fr => format!("En attente : {waits}"),
        Lang::Zh => format!("听牌：{waits}"),
    }
}

pub fn msg_configure(l: Lang) -> &'static str {
    match l {
        Lang::En => "Configure your match and start playing.",
        Lang::Fr => "Configurez votre partie et lancez le jeu.",
        Lang::Zh => "配置对局选项后点击开始。",
    }
}

pub fn msg_roll_dealer(l: Lang) -> &'static str {
    match l {
        Lang::En => "Roll dice to choose the dealer (East).",
        Lang::Fr => "Lancez les dés pour choisir le donneur (Est).",
        Lang::Zh => "掷骰子确定庄家（东）。",
    }
}

pub fn msg_east_first(l: Lang) -> &'static str {
    match l {
        Lang::En => "East to discard — click a tile once to select, twice to discard.",
        Lang::Fr => "À Est de défausser — 1 clic pour sélectionner, 2 clics pour défausser.",
        Lang::Zh => "东家出牌 — 单击选牌，再次点击打出。",
    }
}

pub fn msg_your_turn(l: Lang) -> &'static str {
    match l {
        Lang::En => "Your turn — click a tile to select, click again to discard.",
        Lang::Fr => "Votre tour — cliquez pour sélectionner, puis cliquez encore pour défausser.",
        Lang::Zh => "轮到你 — 单击选牌，再次点击打出。",
    }
}

pub fn msg_sorted(l: Lang) -> &'static str {
    match l {
        Lang::En => "Hand sorted.",
        Lang::Fr => "Main triée.",
        Lang::Zh => "已理牌。",
    }
}

pub fn msg_win(l: Lang) -> &'static str {
    match l {
        Lang::En => "Mahjong! Check the scoring breakdown.",
        Lang::Fr => "Mahjong ! Consultez le détail des points.",
        Lang::Zh => "和牌！请查看番数明细。",
    }
}

pub fn msg_draw(l: Lang) -> &'static str {
    match l {
        Lang::En => "Wall exhausted — hand ends in a draw.",
        Lang::Fr => "Mur épuisé — manche nulle.",
        Lang::Zh => "牌墙摸尽 — 本局流局。",
    }
}

pub fn score_wall_draw_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "流局 • WALL DRAW",
        Lang::Fr => "流局 • MANCHE NULLE",
        Lang::Zh => "流局",
    }
}

pub fn score_wall_draw_desc(l: Lang) -> &'static str {
    match l {
        Lang::En => "No tiles remain in the Live Wall. East keeps the deal.",
        Lang::Fr => "Il ne reste plus de tuiles dans le mur vivant. Est garde la main.",
        Lang::Zh => "牌墙已摸空，东家连庄。",
    }
}

pub fn score_mahjong_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "和牌 • MAHJONG!",
        Lang::Fr => "和牌 • MAHJONG !",
        Lang::Zh => "和牌！",
    }
}

pub fn score_win_mode(l: Lang, all_flowers: bool, self_draw: bool) -> &'static str {
    if all_flowers {
        match l {
            Lang::En => "All 8 Flowers & Seasons",
            Lang::Fr => "Les 8 Fleurs et Saisons",
            Lang::Zh => "八仙过海（集齐八花）",
        }
    } else if self_draw {
        match l {
            Lang::En => "Self-Draw (All 3 players pay)",
            Lang::Fr => "Autopiochage (les 3 adversaires paient)",
            Lang::Zh => "自摸（三家各付）",
        }
    } else {
        match l {
            Lang::En => "Won off Discard",
            Lang::Fr => "Gagné sur défausse",
            Lang::Zh => "点和（放炮家付）",
        }
    }
}

pub fn fan_word(l: Lang) -> &'static str {
    match l {
        Lang::En => "fan",
        Lang::Fr => "fan",
        Lang::Zh => "番",
    }
}

pub fn total_label(l: Lang) -> &'static str {
    match l {
        Lang::En => "TOTAL",
        Lang::Fr => "TOTAL",
        Lang::Zh => "合计",
    }
}

pub fn total_value(l: Lang, total_fan: u32, per_payer: i32) -> String {
    match l {
        Lang::En => format!("{total_fan} fan  ({per_payer} pts per payer)"),
        Lang::Fr => format!("{total_fan} fan  ({per_payer} pts par payeur)"),
        Lang::Zh => format!("{total_fan} 番  （每家 {per_payer} 分）"),
    }
}

pub fn flower_bonus_label(l: Lang, zero_comp: bool) -> &'static str {
    match (l, zero_comp) {
        (Lang::En, true) => "Flowers/Seasons (0-flower compensation)",
        (Lang::En, false) => "Flowers/Seasons bonus",
        (Lang::Fr, true) => "Fleurs/Saisons (compensation 0 fleur)",
        (Lang::Fr, false) => "Bonus Fleurs/Saisons",
        (Lang::Zh, true) => "花牌（无花补偿1番）",
        (Lang::Zh, false) => "花牌加番",
    }
}

pub fn match_complete_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "MATCH COMPLETE",
        Lang::Fr => "PARTIE TERMINÉE",
        Lang::Zh => "对局结束",
    }
}

pub fn champion_label(l: Lang, name: &str) -> String {
    match l {
        Lang::En => format!("Champion: {name}"),
        Lang::Fr => format!("Champion : {name}"),
        Lang::Zh => format!("冠军：{name}"),
    }
}

pub fn guide_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "How to Play Chinese Mahjong",
        Lang::Fr => "Comment jouer au mahjong chinois",
        Lang::Zh => "中国麻将玩法指南",
    }
}

pub fn guide_scoring_title(l: Lang) -> &'static str {
    match l {
        Lang::En => "Fan scoring reference",
        Lang::Fr => "Référence des scores en fan",
        Lang::Zh => "番数参考表",
    }
}

pub fn guide_sections(l: Lang) -> &'static [(&'static str, &'static [&'static str])] {
    match l {
        Lang::En => &[
            (
                "1. The aim",
                &[
                    "Make a legal winning hand before the live wall is exhausted. The usual shape is four melds plus a pair: a meld is a sequence, a triplet, or a kong of four identical tiles.",
                    "Special wins supported here include Seven Pairs, Thirteen Orphans, Greater Honors, Knitted Straight, and collecting all eight Flowers and Seasons when that tile set is enabled.",
                ],
            ),
            (
                "2. Know the tiles",
                &[
                    "The three numbered suits are Dots (筒), Bamboos (索), and Characters (万), ranks 1–9 with four copies of each tile. Honors are four East, South, West, and North winds, plus four each of Red, Green, and White Dragons.",
                    "The optional Flowers and Seasons add eight tiles, making a 144-tile set; switching them off leaves 136 tiles. Expose a Flower or Season as soon as it is drawn, then take a replacement from the dead wall. Each scores 1 fan; all eight together can win the hand. Spare blank tiles are not played.",
                ],
            ),
            (
                "3. Start a hand",
                &[
                    "Seat four players as East, South, West, and North. The game can deal immediately, or use Dice Rolls to select the dealer and wall break. In traditional table play, shuffle the tiles face down and build four two-tier walls: 18 stacks per side with Flowers, or 17 without.",
                    "East rolls to choose the wall side; that side rolls again to locate the break. Deal four tiles at a time until everyone has twelve. East takes two more for 14 total; the other players take one each for 13. Flowers are replaced from the dead wall during dealing.",
                ],
            ),
            (
                "4. Take turns",
                &[
                    "East begins by discarding one tile face up. Play then moves counter-clockwise: South, West, North, and back to East. On your turn, draw one tile from the live wall, consider your hand, and discard one tile to finish the turn.",
                    "Keep useful pairs and sequences together, and watch which tiles have already been discarded. If nobody wins before the live wall runs out, the hand is a draw.",
                ],
            ),
            (
                "5. Make calls",
                &[
                    "A Chow is three consecutive ranks in one suit; it can only use the immediately previous player's discard. A Pung is three identical tiles and may claim a discard from any opponent.",
                    "A Kong is four identical tiles. It can be concealed from your hand, exposed by claiming a discard, or added by placing a fourth tile on an exposed Pung. After declaring a Kong, draw a replacement from the dead wall and then discard.",
                    "If several players claim one discard, Mahjong has priority, then Pung or Kong, then Chow. The player who makes a call reveals the meld and takes the next turn; other players are skipped as needed.",
                    "Robbing the Kong: when a player adds a fourth tile to an exposed Pung, other players may claim that tile for Mahjong before the Kong completes. If nobody claims it, the Kong is completed and a replacement is drawn. Concealed Kongs cannot be robbed.",
                ],
            ),
            (
                "6. Win a hand",
                &[
                    "Call Mahjong when a legal winning tile completes your hand. You may win by drawing it yourself or by claiming another player's discard. Reveal the completed hand to score it.",
                    "The normal winning shape is four melds and a pair. The special shapes listed above do not use that ordinary structure. A hand can also end without a winner when the live wall is empty.",
                    "Guo Shui: if you pass on a Mahjong claim you could have made, you may not win on any discard until you draw your next tile. Self-draw wins are not affected.",
                ],
            ),
            (
                "7. Score and settle",
                &[
                    "The scoring list below groups patterns by fan value. Your total is based on the patterns in the hand, with exclusions preventing some overlapping patterns from being counted together. The menu's minimum-fan option is 0 for casual play or 8 for the Chinese Official-style threshold.",
                    "Flowers and Seasons add 1 fan apiece; if the winner has none, this game awards 1 fan compensation. On a discard win, the discarder pays. On a self-draw, each of the other three players pays.",
                ],
            ),
            (
                "8. Continue the match",
                &[
                    "A match has four wind rounds, East through North, with at least four hands in each round. The dealer keeps East after a win or a wall draw; otherwise the deal passes counter-clockwise. A dealer who keeps winning can extend the match.",
                ],
            ),
            (
                "9. Controls and options",
                &[
                    "Click one of your tiles to select it; click it again or press Discard Selected to discard. Sort Hand rearranges your tiles. When a claim or win is available, choose its action in the bar; choose Pass to decline a discard claim.",
                    "The menu lets you choose 144 or 136 tiles, minimum fan 0 or 8, Easy or Standard AI, Quick Deal or Dice Rolls, wait hints, and corner labels. The Guide button opens this manual.",
                ],
            ),
        ],
        Lang::Fr => &[
            (
                "1. But du jeu",
                &[
                    "Formez une main gagnante valide avant l'épuisement du mur vivant. La forme habituelle comprend quatre combinaisons et une paire : une combinaison est une suite, un brelan ou un kong de quatre tuiles identiques.",
                    "Les victoires spéciales prises en charge comprennent Sept Paires, Treize Orphelins, Grands Honneurs, Suite tricotée et les huit Fleurs et Saisons réunies si cette option est activée.",
                ],
            ),
            (
                "2. Les tuiles",
                &[
                    "Les trois familles numérotées sont Cercles (筒), Bambous (索) et Caractères (万), de 1 à 9 avec quatre exemplaires de chaque tuile. Les honneurs comprennent quatre vents Est, Sud, Ouest et Nord, ainsi que quatre dragons rouges, verts et blancs.",
                    "Les Fleurs et Saisons optionnelles ajoutent huit tuiles : le jeu en compte 144, ou 136 sans elles. Révélez immédiatement toute Fleur ou Saison piochée, puis prenez une tuile de remplacement dans le mur mort. Chaque tuile vaut 1 fan ; les huit réunies peuvent gagner la manche. Les tuiles blanches de réserve ne sont pas jouées.",
                ],
            ),
            (
                "3. Débuter une manche",
                &[
                    "Les quatre joueurs prennent les sièges Est, Sud, Ouest et Nord. Le jeu peut distribuer immédiatement ou utiliser les jets de dés pour choisir le donneur et l'ouverture du mur. À une table traditionnelle, mélangez les tuiles face cachée et construisez quatre murs à deux niveaux : 18 piles par côté avec les Fleurs, 17 sans elles.",
                    "Est lance les dés pour choisir le côté du mur ; ce côté lance à nouveau pour déterminer la brèche. Distribuez par groupes de quatre jusqu'à ce que chacun en ait douze. Est en prend deux de plus (14 au total), les autres une (13). Les Fleurs sont remplacées depuis le mur mort pendant la distribution.",
                ],
            ),
            (
                "4. Jouer un tour",
                &[
                    "Est commence en défaussant une tuile face visible. Le jeu avance ensuite dans le sens antihoraire : Sud, Ouest, Nord, puis Est. À votre tour, piochez dans le mur vivant, examinez votre main et défaussez une tuile pour terminer.",
                    "Gardez ensemble les paires et suites utiles, et observez les tuiles déjà défaussées. Si personne ne gagne avant l'épuisement du mur vivant, la manche est nulle.",
                ],
            ),
            (
                "5. Annoncer une combinaison",
                &[
                    "Un Chow est une suite de trois rangs consécutifs de la même famille ; il ne peut utiliser que la défausse du joueur qui vient juste avant vous. Un Pung est formé de trois tuiles identiques et peut réclamer la défausse de n'importe quel adversaire.",
                    "Un Kong regroupe quatre tuiles identiques. Il peut être caché dans votre main, exposé en réclamant une défausse, ou ajouté à un Pung exposé avec la quatrième tuile. Après un Kong, piochez une tuile de remplacement dans le mur mort, puis défaussez.",
                    "Si plusieurs joueurs réclament la même tuile, Mahjong est prioritaire, puis Pung ou Kong, puis Chow. Le joueur qui annonce révèle sa combinaison et joue le tour suivant ; les joueurs intermédiaires sont sautés si nécessaire.",
                    "Vol de kong : lorsqu'un joueur ajoute une quatrième tuile à un Pung exposé, les autres joueurs peuvent réclamer cette tuile pour Mahjong avant que le Kong ne soit complété. Si personne ne la réclame, le Kong est complété et une tuile de remplacement est piochée. Un Kong caché ne peut pas être volé.",
                ],
            ),
            (
                "6. Gagner une manche",
                &[
                    "Annoncez Mahjong lorsqu'une tuile gagnante complète une main valide. Vous pouvez gagner en la piochant vous-même ou en réclamant la défausse d'un autre joueur. Révélez alors votre main pour le décompte.",
                    "La forme normale comprend quatre combinaisons et une paire. Les formes spéciales ci-dessus n'utilisent pas cette structure ordinaire. Une manche peut aussi se terminer sans gagnant lorsque le mur vivant est vide.",
                    "Guo Shui (过水) : si vous passez une réclamation Mahjong que vous pouviez faire, vous ne pouvez plus gagner sur aucune défausse avant d'avoir pioché votre prochaine tuile. Les victoires en autopiochage ne sont pas affectées.",
                ],
            ),
            (
                "7. Compter les fans et régler",
                &[
                    "Le tableau ci-dessous classe les figures par valeur en fan. Le total dépend des figures présentes, certaines figures qui se recouvrent ne pouvant pas être cumulées. Le menu permet de choisir un minimum de 0 fan (jeu libre) ou de 8 (seuil inspiré du jeu officiel chinois).",
                    "Les Fleurs et Saisons valent 1 fan chacune ; si le gagnant n'en a aucune, le jeu ajoute 1 fan de compensation. Sur une victoire par défausse, le joueur qui l'a défaussée paie. Sur autopiochage, chacun des trois autres joueurs paie.",
                ],
            ),
            (
                "8. Poursuivre la partie",
                &[
                    "Une partie complète comprend quatre tours de vents, d'Est à Nord, avec au moins quatre manches par tour. Le donneur conserve Est après une victoire ou une manche nulle ; sinon, le rôle passe dans le sens antihoraire. Les victoires du donneur peuvent prolonger la partie.",
                ],
            ),
            (
                "9. Commandes et options",
                &[
                    "Cliquez sur une tuile pour la sélectionner ; cliquez à nouveau dessus ou sur Défausser la sélection. Trier la main réorganise vos tuiles. Quand une annonce ou une victoire est possible, choisissez l'action proposée ; Passer décline une réclamation.",
                    "Le menu permet de choisir 144 ou 136 tuiles, un minimum de 0 ou 8 fan, l'IA Facile ou Standard, la distribution rapide ou les dés, les indices d'attente et les repères d'angle. Le bouton Guide ouvre ce manuel.",
                ],
            ),
        ],
        Lang::Zh => &[
            (
                "1. 游戏目标",
                &[
                    "在活牌墙摸完前组成合法和牌。常规和牌由四组面子加一对将牌组成；面子可以是顺子、三张相同的刻子，或四张相同的杠子。",
                    "本游戏还支持七对、十三幺、七星不靠、组合龙，以及启用花牌时集齐八张花牌和季牌的特殊和牌。",
                ],
            ),
            (
                "2. 认识牌张",
                &[
                    "三种数牌为筒、索、万，每种有1至9点，每张各四枚。字牌包括东、南、西、北风各四枚，以及中、发、白三元牌各四枚。",
                    "可选的花牌和季牌共八张：启用时共144张，不启用则为136张。摸到花牌或季牌后立即亮出，并从死墙补一张。每张计1番；集齐八张可直接和牌。备用白板不参与游戏。",
                ],
            ),
            (
                "3. 开始一局",
                &[
                    "四位玩家分别为东、南、西、北。可以快速发牌，也可以选择掷骰决定庄家和开墙位置。传统玩法先将牌面朝下洗匀，再砌四面双层牌墙：启用花牌时每面18墩，不启用时每面17墩。",
                    "东家掷骰选牌墙，所选方位再掷骰确定开口。每家先按每次四张轮流拿牌，直到各有十二张；东家再拿两张共14张，其他玩家各拿一张共13张。发牌时摸到花牌也从死墙补牌。",
                ],
            ),
            (
                "4. 轮流出牌",
                &[
                    "东家先打出一张牌。之后按逆时针顺序轮到南、西、北，再回到东。轮到你时，从活墙摸一张，整理手牌后打出一张，结束本回合。",
                    "把有用的对子和顺子放在一起，并留意桌面上已经打出的牌。若活墙摸完仍无人和牌，本局流局。",
                ],
            ),
            (
                "5. 吃、碰、杠",
                &[
                    "吃是同一花色中连续三张数牌，只能吃紧邻你之前那位玩家打出的牌。碰是三张相同的牌，可以碰任意对手打出的牌。",
                    "杠是四张相同的牌：可暗杠手中的四张牌、明杠别人打出的牌，或将已亮出的碰补成加杠。杠牌后从死墙补摸一张，再打出一张。",
                    "多人同时要同一张弃牌时，优先顺序是和牌，其次碰或杠，最后才是吃。成功鸣牌后亮出组合并接着行动；必要时会跳过其他玩家。",
                    "抢杠：玩家将第四张牌加到已亮出的碰上时，其他玩家可在杠完成前以该牌和牌。若无人和牌，则杠牌完成并补摸一张。暗杠不能被抢。",
                ],
            ),
            (
                "6. 和牌",
                &[
                    "摸到能完成合法牌型的牌，或有人打出你需要的牌时，选择“和牌”。自摸和牌来自自己的摸牌；点和则是拿取其他玩家的弃牌。和牌后亮出整手牌计分。",
                    "常规和牌为四组面子加一对将牌。上文列出的特殊牌型不遵循这套常规结构。活墙耗尽也会结束本局，但没有赢家。",
                    "过水：若你放弃了一次本可和牌的点和，在摸下一张牌之前，你不能再点和任何弃牌。自摸不受影响。",
                ],
            ),
            (
                "7. 计番与结算",
                &[
                    "下面的番表按番值列出牌型。手牌总番由符合的牌型决定，互相包含的部分牌型不能重复计算。菜单可选择起和0番（休闲）或8番（参考中国国标起和门槛）。",
                    "每张花牌和季牌加1番；若赢家没有花牌，本游戏补偿1番。点和由打出和牌张的玩家支付；自摸则由其余三家各自支付。",
                ],
            ),
            (
                "8. 继续整场比赛",
                &[
                    "完整比赛有东、南、西、北四圈，每圈至少进行四局。庄家和牌或流局后连庄；否则庄位按逆时针轮转。庄家连续和牌时，整场比赛会超过十六局。",
                ],
            ),
            (
                "9. 操作与选项",
                &[
                    "点击手牌选择一张；再次点击该牌，或按“打出选中牌”即可打出。“理牌”会重新排列手牌。出现可执行的鸣牌或和牌时，在操作栏中选择；按“过”则放弃此次弃牌。",
                    "菜单可切换144/136张牌、起和0/8番、简单/标准电脑、快速发牌/掷骰、听牌提示及角标。点击“规则”可重新打开本指南。",
                ],
            ),
        ],
    }
}

pub fn fan_name(l: Lang, name_en: &str, name_zh: &str) -> String {
    match l {
        Lang::En => format!("{name_en} ({name_zh})"),
        Lang::Zh => name_zh.to_string(),
        Lang::Fr => {
            let fr = match name_en {
                "All Eight Flowers & Seasons" => "Les 8 Fleurs et Saisons",
                "Big Four Winds" => "Grands quatre vents",
                "Big 3 Dragons" => "Grands trois dragons",
                "All Green" => "Tout vert",
                "Nine Gates" => "Neuf portes",
                "Thirteen Orphans" => "Treize orphelins",
                "All Terminals" => "Toutes extrémités",
                "Little Four Winds" => "Petits quatre vents",
                "Little 3 Dragons" => "Petits trois dragons",
                "All Honors" => "Tous honneurs",
                "Quad Chow" => "Quadruple chow",
                "Four Pungs" => "Quatre pungs consécutifs",
                "Four Chows" => "Quatre chows décalés",
                "3 Kongs" => "Trois kongs",
                "All Terminals and Honors" => "Extrémités et honneurs",
                "Seven Pairs" => "Sept paires",
                "Greater Honors" => "Sept étoiles non tricotées",
                "Full Flush" => "Couleur pure",
                "Upper Tiles" => "Tuiles hautes (7-9)",
                "Pure Straight" => "Grande suite pure",
                "3 Suited Chows" => "Trois suites d'extrémités",
                "Pure Chows" => "Trois chows décalés purs",
                "All Fives" => "Tous les cinq",
                "Triple Pung" => "Triple pung",
                "Knitted Straight" => "Tout non tricoté",
                "Lesser Honors" => "Suite tricotée",
                "Upper Four" => "Supérieur à 5",
                "Lower Four" => "Inférieur à 5",
                "Three Big Winds" => "Trois grands vents",
                "Mixed Straight" => "Grande suite mixte",
                "Reversible Tiles" => "Tuiles réversibles",
                "Mixed 3 Chow" => "Triple chow mixte",
                "Mixed Pungs" => "Trois pungs mixtes consécutifs",
                "All Pungs" => "Tous pungs",
                "One Type" => "Couleur mixte",
                "Mixed Chows" => "Trois chows mixtes décalés",
                "All Types" => "Cinq familles",
                "Outside Hand" => "Main extérieure",
                "Two Melded Kongs" => "Deux kongs exposés",
                "Dragon Pung" => "Pung de dragon",
                "Prevalent Wind" => "Vent dominant",
                "Seat Wind" => "Vent du siège",
                "All Chows" => "Tous chows",
                "Tile Hog" => "Quatre tuiles identiques",
                "Two Concealed Pungs" => "Deux pungs cachés",
                "Concealed Kong" => "Kong caché",
                "Pure Double Chow" => "Double chow pur",
                "Mixed Double Chow" => "Double chow mixte",
                "Short Straight" => "Courte suite",
                "Two Terminal Chows" => "Deux chows d'extrémités",
                "Pung of Terminals" => "Pung d'extrémité/vent",
                "Melded Kong" => "Kong exposé",
                "One Voided Suit" => "Une couleur absente",
                "No Honors" => "Sans honneurs",
                "Chicken Hand" => "Main poulet",
                other => other,
            };
            format!("{fr} ({name_zh})")
        }
    }
}

pub fn guide_patterns(l: Lang) -> &'static [(&'static str, &'static str)] {
    match l {
        Lang::En => &[
            (
                "88 Fan",
                "Big Four Winds 大四喜 • Big 3 Dragons 大三元 • All Green 绿一色 • Nine Gates 九莲宝灯 • Thirteen Orphans 十三幺",
            ),
            (
                "64 Fan",
                "All Terminals 清幺九 • Little Four Winds 小四喜 • Little 3 Dragons 小三元 • All Honors 字一色",
            ),
            ("48 Fan", "Quad Chow 一色四同顺 • Four Pungs 一色四节高"),
            (
                "32 Fan",
                "Four Chows 一色四步高 • 3 Kongs 三杠 • All Terminals & Honors 混幺九",
            ),
            (
                "24 Fan",
                "Seven Pairs 七对 • Greater Honors 七星不靠 • Full Flush 清一色 • Upper Tiles 全大",
            ),
            (
                "16 Fan",
                "Pure Straight 清龙 • 3 Suited Chows 三色双龙会 • Pure Chows 一色三步高 • All Fives 全带五 • Triple Pung 三同刻",
            ),
            (
                "12 Fan",
                "Knitted Straight 全不靠 • Lesser Honors 组合龙 • Upper Four 大于五 • Lower Four 小于五 • Three Big Winds 三风刻",
            ),
            (
                "8 Fan",
                "Mixed Straight 花龙 • Reversible Tiles 推不倒 • Mixed 3 Chow 三色三同顺 • Mixed Pungs 三色三节高",
            ),
            (
                "6 Fan",
                "All Pungs 碰碰和 • One Type 混一色 • Mixed Chows 三色三步高 • All Types 五门齐",
            ),
            ("4 Fan", "Outside Hand 全带幺 • Two Melded Kongs 双明杠"),
            (
                "2 Fan",
                "Dragon Pung 箭刻 • Prevalent Wind 圈风刻 • Seat Wind 门风刻 • All Chows 平和",
            ),
            (
                "",
                "Tile Hog 四归一 • Two Concealed Pungs 双暗刻 • Concealed Kong 暗杠",
            ),
            (
                "1 Fan",
                "Pure Double Chow 一般高 • Mixed Double Chow 喜相逢 • Short Straight 连六 • Two Terminal Chows 老少副",
            ),
            (
                "",
                "Pung of Terminals 幺九刻 • Melded Kong 明杠 • One Voided Suit 缺一门 • No Honors 无字 • Flower Tiles 花牌",
            ),
            (
                "0 Fan",
                "Chicken Hand 鸡和 (no scoring pattern; 1 fan compensation awarded if 0 flowers)",
            ),
        ],
        Lang::Fr => &[
            (
                "88 Fan",
                "Grands 4 Vents 大四喜 • Grands 3 Dragons 大三元 • Tout vert 绿一色 • 9 Portes 九莲宝灯 • 13 Orphelins 十三幺",
            ),
            (
                "64 Fan",
                "Toutes extrémités 清幺九 • Petits 4 Vents 小四喜 • Petits 3 Dragons 小三元 • Tous honneurs 字一色",
            ),
            (
                "48 Fan",
                "Quadruple chow 一色四同顺 • Quatre pungs consécutifs 一色四节高",
            ),
            (
                "32 Fan",
                "Quatre chows décalés 一色四步高 • 3 Kongs 三杠 • Extrémités & honneurs 混幺九",
            ),
            (
                "24 Fan",
                "Sept paires 七对 • 7 étoiles 七星不靠 • Couleur pure 清一色 • Tuiles hautes 全大",
            ),
            (
                "16 Fan",
                "Grande suite pure 清龙 • 3 suites extrémités 三色双龙会 • 3 chows purs 一色三步高 • Tous cinq 全带五 • Triple pung 三同刻",
            ),
            (
                "12 Fan",
                "Tout non tricoté 全不靠 • Suite tricotée 组合龙 • > 5 大于五 • < 5 小于五 • 3 grands vents 三风刻",
            ),
            (
                "8 Fan",
                "Grande suite mixte 花龙 • Réversibles 推不倒 • Triple chow mixte 三色三同顺 • 3 pungs mixtes 三色三节高",
            ),
            (
                "6 Fan",
                "Tous pungs 碰碰和 • Couleur mixte 混一色 • 3 chows mixtes 一/三色三步高 • 5 familles 五门齐",
            ),
            (
                "4 Fan",
                "Main extérieure 全带幺 • Deux kongs exposés 双明杠",
            ),
            (
                "2 Fan",
                "Pung de dragon 箭刻 • Vent dominant 圈风刻 • Vent du siège 门风刻 • Tous chows 平和",
            ),
            (
                "",
                "4 tuiles identiques 四归一 • 2 pungs cachés 双暗刻 • Kong caché 暗杠",
            ),
            (
                "1 Fan",
                "Double chow pur 一般高 • Double chow mixte 喜相逢 • Courte suite 连六 • 2 chows extrémités 老少副",
            ),
            (
                "",
                "Pung d'extrémité/vent 幺九刻 • Kong exposé 明杠 • 1 couleur absente 缺一门 • Sans honneurs 无字 • Fleurs 花牌",
            ),
            (
                "0 Fan",
                "Main poulet 鸡和 (aucune figure ; +1 fan de compensation si 0 fleur)",
            ),
        ],
        Lang::Zh => &[
            ("88 番", "大四喜 • 大三元 • 绿一色 • 九莲宝灯 • 十三幺"),
            ("64 番", "清幺九 • 小四喜 • 小三元 • 字一色"),
            ("48 番", "一色四同顺 • 一色四节高"),
            ("32 番", "一色四步高 • 三杠 • 混幺九"),
            ("24 番", "七对 • 七星不靠 • 清一色 • 全大"),
            ("16 番", "清龙 • 三色双龙会 • 一色三步高 • 全带五 • 三同刻"),
            ("12 番", "全不靠 • 组合龙 • 大于五 • 小于五 • 三风刻"),
            ("8 番", "花龙 • 推不倒 • 三色三同顺 • 三色三节高"),
            ("6 番", "碰碰和 • 混一色 • 三色三步高 • 五门齐"),
            ("4 番", "全带幺 • 双明杠"),
            (
                "2 番",
                "箭刻 • 圈风刻 • 门风刻 • 平和 • 四归一 • 双暗刻 • 暗杠",
            ),
            (
                "1 番",
                "一般高 • 喜相逢 • 连六 • 老少副 • 幺九刻 • 明杠 • 缺一门 • 无字 • 花牌",
            ),
            ("0 番", "鸡和（无番牌型；若无花牌则补偿1番）"),
        ],
    }
}
