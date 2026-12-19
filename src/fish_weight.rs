use rand::Rng;

/// Number of equally likely hidden weight outcomes.
pub const WEIGHT_ROLL_MIN: u32 = 1;
pub const WEIGHT_ROLL_MAX: u32 = 9_900;

/// Converts a hidden roll into a multiplier of the species' minimum weight.
///
/// M(K) = 1.1 + 0.005 * K * (K + 1)
pub fn weight_multiplier(roll: u32) -> Option<f64> {
    if !(WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX).contains(&roll) {
        return None;
    }

    let k = f64::from(roll);
    Some(1.1 + 0.005 * k * (k + 1.0))
}

/// Calculates the fish weight in the same unit as `minimum_weight`.
///
/// The hidden roll is an integer from 1 through 9,900, inclusive.
pub fn calculate_weight(minimum_weight: f64, roll: u32) -> Option<f64> {
    if !minimum_weight.is_finite() || minimum_weight <= 0.0 {
        return None;
    }

    Some(minimum_weight * weight_multiplier(roll)?)
}

/// Performs one independent weight roll and returns the resulting weight.
pub fn roll_weight<R: Rng + ?Sized>(minimum_weight: f64, rng: &mut R) -> Option<f64> {
    if !minimum_weight.is_finite() || minimum_weight <= 0.0 {
        return None;
    }

    let roll = rng.gen_range(WEIGHT_ROLL_MIN..=WEIGHT_ROLL_MAX);
    calculate_weight(minimum_weight, roll)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_both_roll_boundaries() {
        assert!(weight_multiplier(1).is_some());
        assert!(weight_multiplier(9_900).is_some());
    }

    #[test]
    fn rejects_roll_outside_range() {
        assert!(weight_multiplier(0).is_none());
        assert!(weight_multiplier(9_901).is_none());
    }

    #[test]
    fn applies_documented_formula() {
        let expected = 1.1 + 0.005 * 100.0 * 101.0;
        let actual = weight_multiplier(100).unwrap();
        assert!((actual - expected).abs() < 1e-9);
    }

    #[test]
    fn weight_increases_with_roll() {
        assert!(weight_multiplier(2).unwrap() > weight_multiplier(1).unwrap());
        assert!(weight_multiplier(9_900).unwrap() > weight_multiplier(9_899).unwrap());
    }

    #[test]
    fn preserves_minimum_weight_unit() {
        let result = calculate_weight(1.0, 1).unwrap();
        assert!((result - 1.11).abs() < 1e-9);
    }

    #[test]
    fn rejects_invalid_minimum_weight() {
        assert!(calculate_weight(0.0, 1).is_none());
        assert!(calculate_weight(-1.0, 1).is_none());
        assert!(calculate_weight(f64::NAN, 1).is_none());
    }
}
