use crate::domain::ProfileFeatures;

/// Pillar 1: Pennebaker & Ireland Linguistic Style Matching (LSM) + Social Cadence Sync.
///
/// For each of the 9 function-word categories c:
///   LSM_c(u, v) = 1 - |p_u(c) - p_v(c)| / (p_u(c) + p_v(c) + 0.0001)
///
/// Combined 75% pure function-word LSM + 25% Twitter/social cadence similarity
/// (post length, lowercase aesthetic, punctuation rhythm).
pub fn score_lsm(a: &ProfileFeatures, b: &ProfileFeatures) -> (f64, String) {
    let mut sum = 0.0;
    for i in 0..9 {
        let pa = a.lsm_rates[i];
        let pb = b.lsm_rates[i];
        let cat_sim = 1.0 - (pa - pb).abs() / (pa + pb + 0.0001);
        sum += cat_sim.clamp(0.0, 1.0);
    }
    let pure_lsm = sum / 9.0;

    // Social writing cadence similarity
    let len_sim = 1.0 - ((a.avg_post_length - b.avg_post_length).abs() / 220.0).min(1.0);
    let lower_sim = 1.0 - (a.lowercase_ratio - b.lowercase_ratio).abs();
    let punct_sim = 1.0
        - 0.5 * ((a.exclamation_rate - b.exclamation_rate).abs()
            + (a.question_rate - b.question_rate).abs())
            .min(1.0);
    let cadence_sim = 0.4 * len_sim + 0.3 * lower_sim + 0.3 * punct_sim;

    let combined = (0.75 * pure_lsm + 0.25 * cadence_sim).clamp(0.0, 1.0);

    let insight = if combined >= 0.80 {
        format!(
            "Strong unconscious syntax mirror (LSM {:.0}%) with remarkably similar sentence rhythm.",
            pure_lsm * 100.0
        )
    } else if combined >= 0.65 {
        format!(
            "Natural conversational flow (LSM {:.0}%) with complementary pacing.",
            pure_lsm * 100.0
        )
    } else {
        format!(
            "Distinct writing voices (LSM {:.0}%) — different sentence cadence and phrasing habits.",
            pure_lsm * 100.0
        )
    };

    (combined, insight)
}
