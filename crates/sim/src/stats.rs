//! Small descriptive-statistics helpers for research-grade reporting:
//! central tendency, spread, confidence intervals, and Wilson score
//! intervals for binomial pass rates. Pure functions, deterministic.

/// Arithmetic mean; 0.0 for empty input.
pub fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        0.0
    } else {
        xs.iter().sum::<f64>() / xs.len() as f64
    }
}

fn sorted(xs: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = xs.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// Median (middle value; mean of the two middles for even n). None if empty.
pub fn median(xs: &[f64]) -> Option<f64> {
    let v = sorted(xs);
    if v.is_empty() {
        return None;
    }
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid])
    } else {
        Some((v[mid - 1] + v[mid]) / 2.0)
    }
}

/// Nearest-rank percentile: p in [0,100]. None if empty.
pub fn percentile(xs: &[f64], p: f64) -> Option<f64> {
    let v = sorted(xs);
    if v.is_empty() {
        return None;
    }
    let rank = ((p / 100.0) * v.len() as f64).ceil() as usize;
    let idx = rank.clamp(1, v.len()) - 1;
    Some(v[idx])
}

/// Sample standard deviation (n-1 denominator); 0.0 for n < 2.
pub fn stdev(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let m = mean(xs);
    let var = xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (xs.len() - 1) as f64;
    var.sqrt()
}

/// 95% confidence interval for a mean (normal approximation, z = 1.96).
/// Degenerate inputs collapse to [mean, mean].
pub fn ci95_mean(xs: &[f64]) -> (f64, f64) {
    let m = mean(xs);
    if xs.len() < 2 {
        return (m, m);
    }
    let se = stdev(xs) / (xs.len() as f64).sqrt();
    let half = 1.96 * se;
    (m - half, m + half)
}

/// Wilson score interval for a binomial proportion (passed out of total),
/// z = 1.96. Far better calibrated than the normal approximation at the
/// small n and extreme rates typical of eval campaigns.
pub fn wilson_interval(passed: usize, total: usize) -> (f64, f64) {
    if total == 0 {
        return (0.0, 1.0);
    }
    let z = 1.96f64;
    let n = total as f64;
    let phat = passed as f64 / n;
    let denom = 1.0 + z * z / n;
    let centre = (phat + z * z / (2.0 * n)) / denom;
    let half = (z / denom) * ((phat * (1.0 - phat) / n + z * z / (4.0 * n * n)).sqrt());
    ((centre - half).clamp(0.0, 1.0), (centre + half).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        assert_eq!(mean(&[]), 0.0);
        assert_eq!(mean(&[1.0, 2.0, 3.0]), 2.0);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
        assert_eq!(median(&[]), None);
        assert_eq!(percentile(&[1.0, 2.0, 3.0, 4.0], 95.0), Some(4.0));
        assert_eq!(percentile(&[1.0, 2.0, 3.0, 4.0], 50.0), Some(2.0));
        assert!((stdev(&[2.0, 2.0, 2.0]) - 0.0).abs() < 1e-12);
        assert!(stdev(&[1.0, 3.0]) > 0.0);
    }

    #[test]
    fn ci_collapses_and_widens_sensibly() {
        assert_eq!(ci95_mean(&[5.0]), (5.0, 5.0));
        let (lo, hi) = ci95_mean(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert!(lo < 3.0 && hi > 3.0);
        let (lo, hi) = wilson_interval(0, 0);
        assert_eq!((lo, hi), (0.0, 1.0));
        let (lo, hi) = wilson_interval(9, 10);
        assert!(lo > 0.5 && hi <= 1.0 && lo < 0.9);
        let (lo2, hi2) = wilson_interval(90, 100);
        // Same rate, 10x n: interval must be narrower.
        assert!(hi2 - lo2 < hi - lo);
    }
}
