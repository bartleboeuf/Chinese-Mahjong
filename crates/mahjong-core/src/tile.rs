#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub enum Suit {
    Circles,
    Bamboos,
    Characters,
}

impl Suit {
    pub const ALL: [Suit; 3] = [Suit::Circles, Suit::Bamboos, Suit::Characters];

    pub const fn index(self) -> usize {
        match self {
            Suit::Circles => 0,
            Suit::Bamboos => 1,
            Suit::Characters => 2,
        }
    }

    pub const fn from_index(i: usize) -> Self {
        match i {
            0 => Suit::Circles,
            1 => Suit::Bamboos,
            _ => Suit::Characters,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Suit::Circles => "Dots",
            Suit::Bamboos => "Bams",
            Suit::Characters => "Craks",
        }
    }

    pub const fn zh(self) -> &'static str {
        match self {
            Suit::Circles => "筒",
            Suit::Bamboos => "索",
            Suit::Characters => "万",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub enum Wind {
    East = 0,
    South = 1,
    West = 2,
    North = 3,
}

impl Wind {
    pub const ALL: [Wind; 4] = [Wind::East, Wind::South, Wind::West, Wind::North];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn from_index(i: usize) -> Self {
        match i % 4 {
            0 => Wind::East,
            1 => Wind::South,
            2 => Wind::West,
            _ => Wind::North,
        }
    }

    pub const fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Wind::East => "East",
            Wind::South => "South",
            Wind::West => "West",
            Wind::North => "North",
        }
    }

    pub const fn short(self) -> &'static str {
        match self {
            Wind::East => "E",
            Wind::South => "S",
            Wind::West => "W",
            Wind::North => "N",
        }
    }

    pub const fn zh(self) -> &'static str {
        match self {
            Wind::East => "东",
            Wind::South => "南",
            Wind::West => "西",
            Wind::North => "北",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub enum Dragon {
    Red = 0,
    Green = 1,
    White = 2,
}

impl Dragon {
    pub const ALL: [Dragon; 3] = [Dragon::Red, Dragon::Green, Dragon::White];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn from_index(i: usize) -> Self {
        match i % 3 {
            0 => Dragon::Red,
            1 => Dragon::Green,
            _ => Dragon::White,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Dragon::Red => "Red Dragon",
            Dragon::Green => "Green Dragon",
            Dragon::White => "White Dragon",
        }
    }

    pub const fn short(self) -> &'static str {
        match self {
            Dragon::Red => "R",
            Dragon::Green => "G",
            Dragon::White => "Wh",
        }
    }

    pub const fn zh(self) -> &'static str {
        match self {
            Dragon::Red => "中",
            Dragon::Green => "發",
            Dragon::White => "白",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub enum TileKind {
    Suit { suit: Suit, rank: u8 }, // 1..=9
    Wind(Wind),
    Dragon(Dragon),
    Flower(u8), // 1..=4
    Season(u8), // 1..=4
}

pub const NUM_TILE_KINDS: usize = 34;

impl TileKind {
    /// Index in `0..34` for non-flower/season tiles.
    pub const fn index(self) -> Option<usize> {
        match self {
            TileKind::Suit { suit, rank } => Some(suit.index() * 9 + (rank as usize - 1)),
            TileKind::Wind(w) => Some(27 + w.index()),
            TileKind::Dragon(d) => Some(31 + d.index()),
            TileKind::Flower(_) | TileKind::Season(_) => None,
        }
    }

    pub const fn from_index(idx: usize) -> Self {
        if idx < 27 {
            TileKind::Suit {
                suit: Suit::from_index(idx / 9),
                rank: (idx % 9) as u8 + 1,
            }
        } else if idx < 31 {
            TileKind::Wind(Wind::from_index(idx - 27))
        } else {
            TileKind::Dragon(Dragon::from_index(idx - 31))
        }
    }

    pub const fn sort_key(self) -> u8 {
        match self {
            TileKind::Suit { suit, rank } => suit.index() as u8 * 9 + (rank - 1),
            TileKind::Wind(w) => 27 + w.index() as u8,
            TileKind::Dragon(d) => 31 + d.index() as u8,
            TileKind::Flower(n) => 34 + (n - 1),
            TileKind::Season(n) => 38 + (n - 1),
        }
    }

    pub const fn is_suit(self) -> bool {
        matches!(self, TileKind::Suit { .. })
    }

    pub const fn suit(self) -> Option<Suit> {
        match self {
            TileKind::Suit { suit, .. } => Some(suit),
            _ => None,
        }
    }

    pub const fn rank(self) -> Option<u8> {
        match self {
            TileKind::Suit { rank, .. } => Some(rank),
            _ => None,
        }
    }

    pub const fn is_terminal(self) -> bool {
        matches!(self, TileKind::Suit { rank: 1 | 9, .. })
    }

    pub const fn is_honor(self) -> bool {
        matches!(self, TileKind::Wind(_) | TileKind::Dragon(_))
    }

    pub const fn is_terminal_or_honor(self) -> bool {
        self.is_terminal() || self.is_honor()
    }

    pub const fn is_flower_or_season(self) -> bool {
        matches!(self, TileKind::Flower(_) | TileKind::Season(_))
    }

    /// Green tiles for All Green (绿一色): 2, 3, 4, 6, 8 Bams and Green Dragon.
    pub const fn is_green(self) -> bool {
        matches!(
            self,
            TileKind::Suit {
                suit: Suit::Bamboos,
                rank: 2 | 3 | 4 | 6 | 8
            } | TileKind::Dragon(Dragon::Green)
        )
    }

    /// Vertically symmetric tiles for Reversible Tiles (推不倒).
    pub const fn is_reversible(self) -> bool {
        matches!(
            self,
            TileKind::Suit {
                suit: Suit::Circles,
                rank: 1 | 2 | 3 | 4 | 5 | 8 | 9
            } | TileKind::Suit {
                suit: Suit::Bamboos,
                rank: 2 | 4 | 5 | 6 | 8 | 9
            } | TileKind::Dragon(Dragon::White)
        )
    }

    pub fn label_en(self) -> &'static str {
        match self {
            TileKind::Suit {
                suit: Suit::Circles,
                rank,
            } => match rank {
                1 => "1 Dot",
                2 => "2 Dots",
                3 => "3 Dots",
                4 => "4 Dots",
                5 => "5 Dots",
                6 => "6 Dots",
                7 => "7 Dots",
                8 => "8 Dots",
                _ => "9 Dots",
            },
            TileKind::Suit {
                suit: Suit::Bamboos,
                rank,
            } => match rank {
                1 => "1 Bam",
                2 => "2 Bams",
                3 => "3 Bams",
                4 => "4 Bams",
                5 => "5 Bams",
                6 => "6 Bams",
                7 => "7 Bams",
                8 => "8 Bams",
                _ => "9 Bams",
            },
            TileKind::Suit {
                suit: Suit::Characters,
                rank,
            } => match rank {
                1 => "1 Crak",
                2 => "2 Craks",
                3 => "3 Craks",
                4 => "4 Craks",
                5 => "5 Craks",
                6 => "6 Craks",
                7 => "7 Craks",
                8 => "8 Craks",
                _ => "9 Craks",
            },
            TileKind::Wind(w) => w.name(),
            TileKind::Dragon(d) => d.name(),
            TileKind::Flower(n) => match n {
                1 => "Plum",
                2 => "Orchid",
                3 => "Chrysanthemum",
                _ => "Bamboo",
            },
            TileKind::Season(n) => match n {
                1 => "Spring",
                2 => "Summer",
                3 => "Autumn",
                _ => "Winter",
            },
        }
    }

    pub fn zh_char(self) -> &'static str {
        match self {
            TileKind::Suit {
                suit: Suit::Characters,
                rank,
            } => match rank {
                1 => "一",
                2 => "二",
                3 => "三",
                4 => "四",
                5 => "五",
                6 => "六",
                7 => "七",
                8 => "八",
                _ => "九",
            },
            TileKind::Wind(w) => w.zh(),
            TileKind::Dragon(d) => d.zh(),
            TileKind::Flower(n) => match n {
                1 => "梅",
                2 => "兰",
                3 => "菊",
                _ => "竹",
            },
            TileKind::Season(n) => match n {
                1 => "春",
                2 => "夏",
                3 => "秋",
                _ => "冬",
            },
            TileKind::Suit { suit, .. } => suit.zh(),
        }
    }

    pub fn short_code(self) -> String {
        match self {
            TileKind::Suit {
                suit: Suit::Circles,
                rank,
            } => format!("{rank}D"),
            TileKind::Suit {
                suit: Suit::Bamboos,
                rank,
            } => format!("{rank}B"),
            TileKind::Suit {
                suit: Suit::Characters,
                rank,
            } => format!("{rank}C"),
            TileKind::Wind(w) => w.short().to_string(),
            TileKind::Dragon(d) => d.short().to_string(),
            TileKind::Flower(n) => format!("F{n}"),
            TileKind::Season(n) => format!("S{n}"),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Tile {
    pub id: u8,
    pub kind: TileKind,
}

pub type HandCounts = [u8; NUM_TILE_KINDS];

pub fn build_deck(include_flowers: bool) -> Vec<Tile> {
    let mut tiles = Vec::with_capacity(if include_flowers { 144 } else { 136 });
    let mut id: u8 = 0;
    for kind_idx in 0..NUM_TILE_KINDS {
        let kind = TileKind::from_index(kind_idx);
        for _ in 0..4 {
            tiles.push(Tile { id, kind });
            id += 1;
        }
    }
    if include_flowers {
        for n in 1..=4 {
            tiles.push(Tile {
                id,
                kind: TileKind::Flower(n),
            });
            id += 1;
        }
        for n in 1..=4 {
            tiles.push(Tile {
                id,
                kind: TileKind::Season(n),
            });
            id += 1;
        }
    }
    tiles
}

pub fn counts_from_tiles(tiles: &[Tile]) -> HandCounts {
    let mut counts = [0u8; NUM_TILE_KINDS];
    for t in tiles {
        if let Some(idx) = t.kind.index() {
            counts[idx] += 1;
        }
    }
    counts
}
