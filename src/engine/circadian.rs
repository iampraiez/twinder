use crate::domain::ProfileFeatures;

/// Pillar 5: Circadian Rhythm & Conversational Cadence.
///
/// Uses exact 1D Circular Earth Mover's Distance (Wasserstein-1 on the 24-hour circle)
/// normalized by the maximum circular shift (12 hours), blended with posting cadence similarity.
pub fn score_circadian(a: &ProfileFeatures, b: &ProfileFeatures) -> (f64, Vec<usize>, String) {
    let emd_hours = circular_emd_24h(&a.circadian_24h, &b.circadian_24h);
    let clock_sim = (1.0 - (emd_hours / 12.0)).clamp(0.0, 1.0);

    // Log-ratio posting cadence similarity
    let ratio = ((a.posts_per_day + 0.25) / (b.posts_per_day + 0.25)).ln().abs();
    let cadence_sim = (-0.5 * ratio).exp().clamp(0.0, 1.0);

    let combined = (0.70 * clock_sim + 0.30 * cadence_sim).clamp(0.0, 1.0);

    // Find top 3 peak overlap UTC hours where both users are simultaneously active
    let mut overlap: Vec<(usize, f64)> = (0..24)
        .map(|h| (h, a.circadian_24h[h].min(b.circadian_24h[h])))
        .collect();
    overlap.sort_by(|x, y| y.1.total_cmp(&x.1));
    let peak_hours: Vec<usize> = overlap
        .into_iter()
        .take(3)
        .filter(|(_, v)| *v > 0.01)
        .map(|(h, _)| h)
        .collect();

    let insight = if combined >= 0.78 {
        format!(
            "Tightly synced posting clocks (shift ~{:.1}h) — frequently online during the same hours.",
            emd_hours
        )
    } else if combined >= 0.55 {
        format!(
            "Moderate schedule overlap (shift ~{:.1}h) with shared active windows.",
            emd_hours
        )
    } else {
        format!(
            "Offset chronotypes or timezones (shift ~{:.1}h) — more async pen-pals than live reply-partners.",
            emd_hours
        )
    };

    (combined, peak_hours, insight)
}

/// Exact Circular Earth Mover's Distance (Wasserstein-1) on a 24-bin circle.
///
/// Theorem (Rabin et al. / Cabrelli & Molter):
/// Let c_k = sum_{i=0..=k} (p_i - q_i). Then:
///   W_1^circ(p, q) = sum_{k=0..23} |c_k - median(c)|
pub fn circular_emd_24h(p: &[f64; 24], q: &[f64; 24]) -> f64 {
    let mut cdf_diff = [0.0_f64; 24];
    let mut running = 0.0;
    for i in 0..24 {
        running += p[i] - q[i];
        cdf_diff[i] = running;
    }

    let mut sorted = cdf_diff;
    sorted.sort_by(|x, y| x.total_cmp(y));
    let median = 0.5 * (sorted[11] + sorted[12]);

    cdf_diff.iter().map(|v| (v - median).abs()).sum()
}
