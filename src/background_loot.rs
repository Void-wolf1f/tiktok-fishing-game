//! Independent, level-scaled background fishing rolls.
//! Background outcomes intentionally exclude Epic, Legendary, Mythic and Secret.

use rand::Rng;
use serde::{Deserialize, Serialize};

pub const MIN_LEVEL: u16 = 1;
pub const MAX_LEVEL: u16 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundOutcome { Common, Uncommon, Rare, Trash, Failed }

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LootChances {
    pub common: f64,
    pub uncommon: f64,
    pub rare: f64,
    pub trash: f64,
    pub failed: f64,
}

impl LootChances {
    pub fn total(self) -> f64 {
        self.common + self.uncommon + self.rare + self.trash + self.failed
    }
    fn normalized(self) -> Self {
        let t = self.total();
        Self { common:self.common/t, uncommon:self.uncommon/t, rare:self.rare/t, trash:self.trash/t, failed:self.failed/t }
    }
}

#[derive(Clone, Copy)]
struct Anchor { level:u16, odds:LootChances }

// Percentages. Anchors are linearly interpolated and normalized.
const A: [Anchor;9] = [
    Anchor{level:1, odds:LootChances{common:15.0,uncommon:10.0,rare:5.0,trash:10.0,failed:60.0}},
    Anchor{level:10,odds:LootChances{common:15.0,uncommon:15.0,rare:10.0,trash:10.0,failed:50.0}},
    Anchor{level:25,odds:LootChances{common:15.0,uncommon:20.0,rare:20.0,trash:5.0,failed:40.0}},
    Anchor{level:50,odds:LootChances{common:15.0,uncommon:25.0,rare:35.0,trash:2.0,failed:23.0}},
    Anchor{level:100,odds:LootChances{common:15.0,uncommon:35.0,rare:50.0,trash:0.0,failed:0.0}},
    Anchor{level:250,odds:LootChances{common:10.0,uncommon:30.0,rare:60.0,trash:0.0,failed:0.0}},
    Anchor{level:500,odds:LootChances{common:5.0,uncommon:25.0,rare:70.0,trash:0.0,failed:0.0}},
    Anchor{level:750,odds:LootChances{common:2.0,uncommon:18.0,rare:80.0,trash:0.0,failed:0.0}},
    Anchor{level:1000,odds:LootChances{common:1.0,uncommon:9.0,rare:90.0,trash:0.0,failed:0.0}},
];

pub fn chances_for_level(level:u16)->LootChances {
    let level=level.clamp(MIN_LEVEL,MAX_LEVEL);
    if level<=A[0].level { return A[0].odds.normalized(); }
    if level>=A[A.len()-1].level { return A[A.len()-1].odds.normalized(); }
    let i=A.iter().position(|a|a.level>=level).expect("level bounded");
    let lo=A[i-1]; let hi=A[i];
    let t=(level-lo.level) as f64/(hi.level-lo.level) as f64;
    let mix=|x:f64,y:f64| x+(y-x)*t;
    LootChances{
        common:mix(lo.odds.common,hi.odds.common),
        uncommon:mix(lo.odds.uncommon,hi.odds.uncommon),
        rare:mix(lo.odds.rare,hi.odds.rare),
        trash:mix(lo.odds.trash,hi.odds.trash),
        failed:mix(lo.odds.failed,hi.odds.failed),
    }.normalized()
}

pub fn roll_background<R:Rng+?Sized>(level:u16,rng:&mut R)->BackgroundOutcome {
    let c=chances_for_level(level);
    let r=rng.gen::<f64>();
    let mut edge=c.common;
    if r<edge{return BackgroundOutcome::Common}
    edge+=c.uncommon;
    if r<edge{return BackgroundOutcome::Uncommon}
    edge+=c.rare;
    if r<edge{return BackgroundOutcome::Rare}
    edge+=c.trash;
    if r<edge{return BackgroundOutcome::Trash}
    BackgroundOutcome::Failed
}

/// A viewer watching the live stream remains eligible even while queued.
pub fn can_roll_background(is_watching_live:bool)->bool { is_watching_live }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn level_one_is_the_configured_distribution() {
        let c=chances_for_level(1);
        assert!((c.common-0.15).abs()<1e-9);
        assert!((c.uncommon-0.10).abs()<1e-9);
        assert!((c.rare-0.05).abs()<1e-9);
        assert!((c.trash-0.10).abs()<1e-9);
        assert!((c.failed-0.60).abs()<1e-9);
    }
    #[test]
    fn level_100_and_above_has_no_trash_or_failure() {
        for level in 100..=1000 {
            let c=chances_for_level(level);
            assert_eq!(c.trash,0.0);
            assert_eq!(c.failed,0.0);
        }
    }
    #[test]
    fn all_levels_sum_to_one() {
        for level in 1..=1000 {
            assert!((chances_for_level(level).total()-1.0).abs()<1e-9);
        }
    }
    #[test]
    fn levels_are_clamped() {
        assert_eq!(chances_for_level(0).total(),chances_for_level(1).total());
        assert_eq!(chances_for_level(2000).total(),chances_for_level(1000).total());
    }
}
