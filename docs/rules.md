# Rules & Scoring Reference

Derived from `rules/How-to-Play-Chinese-Mahjong.htm` (Cantonese-style core gameplay + Chinese Official-inspired scoring).

## Tile Set

- **Winds (16)**: 4 × East `东`, South `南`, West `西`, North `北`
- **Dragons (12)**: 4 × Red `中`, Green `發`, White `白`
- **Suits (108)**: Circles/Dots `筒`, Bamboos/Bams `索`, Characters/Craks `万` (ranks `1–9`, 4 each)
- **Flowers & Seasons (8, optional)**: Plum/Orchid/Chrysanthemum/Bamboo + Spring/Summer/Autumn/Winter (`144` tiles total, or `136` without)

## Seating & Flow

- Counter-clockwise order: **East (bottom) → South (right) → West (top) → North (left)**.
- **Wall break**: East rolls 2 dice (`d1`) to select wall side counting CCW from East; that seat rolls 2 dice (`d2`) and breaks `d1 + d2` stacks right-to-left.
- **Dealing**: 12 tiles each in sets of 4; East takes 2 more (`14`), others take 1 (`13`). Flowers/Seasons are exposed immediately and replaced from the Dead Wall.
- **Claims (priority order)**:
  1. **Mahjong 和** (any player)
  2. **Pung 碰 / Exposed Kong 杠** (any player)
  3. **Chow 吃** (next player CCW only)
- **Kongs**: Exposed (from discard), Concealed (4 in hand), Added (4th tile on exposed Pung). All draw a Dead Wall replacement.
- **Win conditions**: `4 melds + 1 pair`, `Seven Pairs`, `Thirteen Orphans`, `Greater Honors`, `Knitted Straight`, or all `8 Flowers & Seasons`.
- **Payments**: Discard win → discarder pays; Self-draw win → all 3 opponents pay.
- **Dealer rotation**: East keeps deal on East win or wall draw; otherwise deal rotates CCW. A match spans 4 wind rounds (minimum 16 hands).

## Scoring Tiers (Fan 番)

| Fan | Patterns |
| ---: | :--- |
| **88** | Big Four Winds 大四喜 · Big 3 Dragons 大三元 · All Green 绿一色 · Nine Gates 九莲宝灯 · Thirteen Orphans 十三幺 |
| **64** | All Terminals 清幺九 · Little Four Winds 小四喜 · Little 3 Dragons 小三元 · All Honors 字一色 |
| **48** | Quad Chow 一色四同顺 · Four Pungs 一色四节高 |
| **32** | Four Chows 一色四步高 · 3 Kongs 三杠 · All Terminals and Honors 混幺九 |
| **24** | Seven Pairs 七对 · Greater Honors 七星不靠 · Full Flush 清一色 · Upper Tiles 全大 |
| **16** | Pure Straight 清龙 · 3 Suited Chows 三色双龙会 · Pure Chows 一色三步高 · All Fives 全带五 · Triple Pung 三同刻 |
| **12** | Knitted Straight 全不靠 · Lesser Honors 组合龙 · Upper Four 大于五 · Lower Four 小于五 · Three Big Winds 三风刻 |
| **8** | Mixed Straight 花龙 · Reversible Tiles 推不倒 · Mixed 3 Chow 三色三同顺 · Mixed Pungs 三色三节高 |
| **6** | All Pungs 碰碰和 · One Type 混一色 · Mixed Chows 三色三步高 · All Types 五门齐 |
| **4** | Outside Hand 全带幺 · Two Melded Kongs 双明杠 |
| **2** | Dragon Pung 箭刻 · Prevalent Wind 圈风刻 · Seat Wind 门风刻 · All Chows 平和 · Tile Hog 四归一 · Two Concealed Pungs 双暗刻 · Concealed Kong 暗杠 |
| **1** | Pure Double Chow 一般高 · Mixed Double Chow 喜相逢 · Short Straight 连六 · Two Terminal Chows 老少副 · Pung of Terminals 幺九刻 · Melded Kong 明杠 · One Voided Suit 缺一门 · No Honors 无字 · Flower Tiles 花牌 |
| **0** | Chicken Hand 鸡和 |

**Flower/Season bonus** (144-tile mode): `+1` fan per tile held; **`+1` compensation** if winner has `0` tiles.

## Source Ambiguities & Engine Defaults

| Item | Default in `GameConfig` | Note |
| :--- | :--- | :--- |
| Dead Wall reserve | `0` (tail draw until exhausted) | Unspecified in source doc; configurable reserve supported |
| Wall draw direction | `Clockwise` | Standard play (source doc says CCW) |
| Scoring combination | `AdditiveWithExclusions` | Prevents double-counting implied sub-patterns |
| `All Chows 平和` | `strict_all_chows = true` | Source doc forbids honors and terminals |
| Minimum fan | `0` (toggleable to `8`) | Casual default allows Chicken Hand |
| `双明幺` / `七星不靠` / `全不靠` / `组合龙` | Implemented by Chinese definitions | Fixes typos/shifted English names in the HTML table |
| Guo Shui 过水 | `enable_guo_shui = true` | After passing a legal Mahjong claim, that seat cannot win on discards until its next draw (a pung/chow claim does not draw) |
| Robbing the Kong 抢杠 | `enable_robbing_kong = true` | Declaring an Added Kong (upgrading an exposed pung) opens a Mahjong-only window; a robbed kong pays like a discard win (the kong declarer is the sole payer). Concealed kongs cannot be robbed |
