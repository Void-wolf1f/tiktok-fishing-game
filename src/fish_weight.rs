use rand::Rng;

pub const WEIGHT_ROLL_MIN: u32 = 1;
pub const WEIGHT_ROLL_MAX: u32 = 9_900;

/// T(K) = 1 + 2 + ... + K = K * (K + 1) / 2.
pub fn cumulative_denominator(stage: u32) -> Option<u64> {
    if !(WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX).contains(&stage) { return None; }
    let k = u64::from(stage);
    Some(k * (k + 1) / 2)
}

/// P(reach at least K) = 1 / T(K).
pub fn probability_at_least(stage: u32) -> Option<f64> {
    Some(1.0 / cumulative_denominator(stage)? as f64)
}

/// Exact-stage probability is the difference between adjacent cumulative thresholds.
pub fn probability_exact(stage: u32) -> Option<f64> {
    let current = probability_at_least(stage)?;
    if stage == WEIGHT_ROLL_MAX { return Some(current); }
    Some(current - probability_at_least(stage + 1)?)
}

/// Starts at K1 and advances K -> K+1 with probability K/(K+2).
/// Thus P(reaching K) = product(i/(i+2)) = 2/(K(K+1)) = 1/T(K).
pub fn roll_stage<R: Rng + ?Sized>(rng: &mut R) -> u32 {
    let mut stage = WEIGHT_ROLL_MIN;
    while stage < WEIGHT_ROLL_MAX {
        if rng.gen_ratio(stage, stage + 2) { stage += 1; } else { break; }
    }
    stage
}

/// M(K) = 1.1 + 0.005 * K * (K + 1).
pub fn weight_multiplier(stage: u32) -> Option<f64> {
    if !(WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX).contains(&stage) { return None; }
    let k = f64::from(stage);
    Some(1.1 + 0.005 * k * (k + 1.0))
}

pub fn calculate_weight(minimum_weight: f64, stage: u32) -> Option<f64> {
    if !minimum_weight.is_finite() || minimum_weight <= 0.0 { return None; }
    Some(minimum_weight * weight_multiplier(stage)?)
}

pub fn roll_weight<R: Rng + ?Sized>(minimum_weight: f64, rng: &mut R) -> Option<f64> {
    if !minimum_weight.is_finite() || minimum_weight <= 0.0 { return None; }
    calculate_weight(minimum_weight, roll_stage(rng))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn triangular_denominators_match_design_examples() {
        assert_eq!(cumulative_denominator(1), Some(1));
        assert_eq!(cumulative_denominator(2), Some(3));
        assert_eq!(cumulative_denominator(3), Some(6));
        assert_eq!(cumulative_denominator(1_000), Some(500_500));
        assert_eq!(cumulative_denominator(9_900), Some(49_009_950));
    }

    #[test]
    fn cumulative_probabilities_match_design_examples() {
        assert_eq!(probability_at_least(1), Some(1.0));
        assert!((probability_at_least(2).unwrap() - 1.0 / 3.0).abs() < 1e-12);
        assert!((probability_at_least(3).unwrap() - 1.0 / 6.0).abs() < 1e-12);
        assert!((probability_at_least(1_000).unwrap() - 1.0 / 500_500.0).abs() < 1e-15);
    }

    #[test]
    fn exact_stage_probability_is_difference_of_thresholds() {
        assert!((probability_exact(1).unwrap() - 2.0 / 3.0).abs() < 1e-12);
        assert!((probability_exact(2).unwrap() - 1.0 / 6.0).abs() < 1e-12);
        assert!((probability_exact(3).unwrap() - 1.0 / 15.0).abs() < 1e-12);
    }

    #[test]
    fn exact_probabilities_sum_to_one() {
        let total: f64 = (WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX)
            .map(|stage| probability_exact(stage).unwrap()).sum();
        assert!((total - 1.0).abs() < 1e-12);
    }

    #[test]
    fn rejects_invalid_stages() {
        assert_eq!(cumulative_denominator(0), None);
        assert_eq!(cumulative_denominator(9_901), None);
        assert_eq!(probability_exact(0), None);
    }

    #[test]
    fn weight_formula_and_boundaries_are_preserved() {
        assert!((weight_multiplier(1).unwrap() - 1.11).abs() < 1e-9);
        assert!((weight_multiplier(100).unwrap() - 51.6).abs() < 1e-9);
        assert!((weight_multiplier(9_900).unwrap() - 490_100.6).abs() < 1e-7);
        assert!(weight_multiplier(0).is_none());
        assert!(weight_multiplier(9_901).is_none());
    }

    #[test]
    fn validates_minimum_weight() {
        assert!((calculate_weight(1.0, 1).unwrap() - 1.11).abs() < 1e-9);
        assert!(calculate_weight(0.0, 1).is_none());
        assert!(calculate_weight(-1.0, 1).is_none());
        assert!(calculate_weight(f64::NAN, 1).is_none());
    }

    #[test]
    fn seeded_stage_roll_stays_in_range() {
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        for _ in 0..10_000 {
            let stage = roll_stage(&mut rng);
            assert!((WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX).contains(&stage));
        }
    }
}
