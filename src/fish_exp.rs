pub const BASE_EXP_PER_GRAM: f64 = 10.0;
pub const STAGE_EXP_FACTOR: f64 = 0.10;

/// EXP = (10 EXP/g × actual weight in grams) × (K × 10%).
pub fn calculate_fish_exp(actual_weight_grams: f64, stage: u32) -> Option<f64> {
    if !actual_weight_grams.is_finite() || actual_weight_grams <= 0.0 { return None; }
    if !(crate::fish_weight::WEIGHT_ROLL_MIN..=crate::fish_weight::WEIGHT_ROLL_MAX)
        .contains(&stage) { return None; }

    Some((BASE_EXP_PER_GRAM * actual_weight_grams)
        * (f64::from(stage) * STAGE_EXP_FACTOR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_100kg_at_k1000_example() {
        assert_eq!(calculate_fish_exp(100_000.0, 1_000), Some(100_000_000.0));
    }

    #[test]
    fn validates_weight_and_stage() {
        assert!(calculate_fish_exp(0.0, 1).is_none());
        assert!(calculate_fish_exp(f64::NAN, 1).is_none());
        assert!(calculate_fish_exp(1.0, 0).is_none());
        assert!(calculate_fish_exp(1.0, 9_901).is_none());
    }
}
