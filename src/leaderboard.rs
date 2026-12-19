//! Deterministic leaderboard aggregation for the four harbor billboards.
//! Store measurements in integer base units to avoid floating-point ranking drift.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity { Common, Uncommon, Rare, Epic, Legendary, Mythic, Secret }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FishRecord {
    pub species_id: String,
    pub display_name: String,
    /// Weight in whole milligrams. Use the same unit for every species.
    pub weight_mg: u64,
    pub rarity: Rarity,
    /// Unix time in milliseconds; used for stable tie-breaking.
    pub caught_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerStats {
    pub player_id: String,
    pub display_name: String,
    pub level: u16,
    pub biggest_fish: Option<FishRecord>,
    pub highest_rarity_fish: Option<FishRecord>,
    /// Total gift units, not monetary value. Gift streaks/combos should be
    /// normalized by the connector before updating this counter.
    pub gift_units: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardEntry {
    pub player_id: String,
    pub display_name: String,
    pub metric: String,
    pub fish: Option<FishRecord>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderboardSnapshot {
    pub highest_level: Option<BoardEntry>,
    pub biggest_fish: Option<BoardEntry>,
    pub highest_rarity: Option<BoardEntry>,
    pub most_gifts: Option<BoardEntry>,
}

impl LeaderboardSnapshot {
    /// Build all four boards from the same authoritative player-state snapshot.
    /// Ties are resolved deterministically by earlier achievement, then player ID.
    pub fn from_players(players: &[PlayerStats]) -> Self {
        let highest_level = players.iter().max_by(|a, b| {
            a.level.cmp(&b.level).then_with(|| a.player_id.cmp(&b.player_id).reverse())
        }).map(|p| BoardEntry {
            player_id: p.player_id.clone(), display_name: p.display_name.clone(),
            metric: format!("Level {}", p.level), fish: None,
        });

        let biggest_fish = players.iter().filter_map(|p| p.biggest_fish.as_ref().map(|f| (p, f)))
            .max_by(|(pa, fa), (pb, fb)| fa.weight_mg.cmp(&fb.weight_mg)
                .then_with(|| fb.caught_at_ms.cmp(&fa.caught_at_ms))
                .then_with(|| pb.player_id.cmp(&pa.player_id)))
            .map(|(p, f)| BoardEntry {
                player_id: p.player_id.clone(), display_name: p.display_name.clone(),
                metric: format!("{} mg", f.weight_mg), fish: Some(f.clone()),
            });

        let highest_rarity = players.iter().filter_map(|p| p.highest_rarity_fish.as_ref().map(|f| (p, f)))
            .max_by(|(pa, fa), (pb, fb)| fa.rarity.cmp(&fb.rarity)
                .then_with(|| fa.weight_mg.cmp(&fb.weight_mg))
                .then_with(|| fb.caught_at_ms.cmp(&fa.caught_at_ms))
                .then_with(|| pb.player_id.cmp(&pa.player_id)))
            .map(|(p, f)| BoardEntry {
                player_id: p.player_id.clone(), display_name: p.display_name.clone(),
                metric: format!("{:?} · {} mg", f.rarity, f.weight_mg), fish: Some(f.clone()),
            });

        let most_gifts = players.iter().max_by(|a, b| a.gift_units.cmp(&b.gift_units)
            .then_with(|| b.player_id.cmp(&a.player_id)))
            .filter(|p| p.gift_units > 0)
            .map(|p| BoardEntry {
                player_id: p.player_id.clone(), display_name: p.display_name.clone(),
                metric: format!("{} gift units", p.gift_units), fish: None,
            });

        Self { highest_level, biggest_fish, highest_rarity, most_gifts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fish(rarity: Rarity, weight_mg: u64, caught_at_ms: u64) -> FishRecord {
        FishRecord { species_id: "test_fish".into(), display_name: "Test Fish".into(), weight_mg, rarity, caught_at_ms }
    }
    fn player(id: &str, level: u16, weight: u64, rarity: Rarity, gifts: u64) -> PlayerStats {
        let f = fish(rarity, weight, 100);
        PlayerStats { player_id: id.into(), display_name: id.into(), level,
            biggest_fish: Some(f.clone()), highest_rarity_fish: Some(f), gift_units: gifts }
    }
    #[test]
    fn four_boards_are_aggregated_from_one_snapshot() {
        let players = vec![player("a", 12, 900, Rarity::Epic, 5), player("b", 8, 1500, Rarity::Secret, 20)];
        let boards = LeaderboardSnapshot::from_players(&players);
        assert_eq!(boards.highest_level.unwrap().player_id, "a");
        assert_eq!(boards.biggest_fish.unwrap().player_id, "b");
        assert_eq!(boards.highest_rarity.unwrap().player_id, "b");
        assert_eq!(boards.most_gifts.unwrap().player_id, "b");
    }
    #[test]
    fn gift_board_is_empty_until_a_valid_gift_is_recorded() {
        let boards = LeaderboardSnapshot::from_players(&[player("a", 1, 1, Rarity::Common, 0)]);
        assert!(boards.most_gifts.is_none());
    }
    #[test]
    fn secret_ranks_above_all_other_rarities() {
        assert!(Rarity::Secret > Rarity::Mythic);
        assert!(Rarity::Mythic > Rarity::Legendary);
    }
}
