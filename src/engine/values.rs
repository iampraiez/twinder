use crate::domain::ProfileFeatures;

/// Pillar 3: Schwartz Basic Human Values Circumplex + Moral Foundations Theory (JSD).
///
/// S_values(u, v) = 0.5 * (1 + cos(theta_u - theta_v)) / 2
///                + 0.5 * (1 - sqrt(JSD(M_u || M_v)))
pub fn score_values(a: &ProfileFeatures, b: &ProfileFeatures) -> (f64, String) {
    // Circular angular similarity on Schwartz's 2D value circumplex
    let delta_theta = a.schwartz_angle_rad - b.schwartz_angle_rad;
    let schwartz_sim = (1.0 + delta_theta.cos()) / 2.0;

    // Jensen-Shannon Divergence (base 2, bounded in [0, 1]) over the 5 Moral Foundations
    let jsd = jensen_shannon_divergence(&a.moral_foundations, &b.moral_foundations);
    let js_distance = jsd.clamp(0.0, 1.0).sqrt();
    let mft_sim = (1.0 - js_distance).clamp(0.0, 1.0);

    let combined = (0.50 * schwartz_sim + 0.50 * mft_sim).clamp(0.0, 1.0);

    let insight = if combined >= 0.80 {
        "Deep worldview alignment across both motivational values and moral framing.".to_string()
    } else if combined >= 0.62 {
        "Compatible core values with enough perspective diversity to keep discussions interesting."
            .to_string()
    } else {
        "Contrasting motivational priorities on the Schwartz value circumplex — likely to see issues differently."
            .to_string()
    };

    (combined, insight)
}

pub fn jensen_shannon_divergence(p: &[f64; 5], q: &[f64; 5]) -> f64 {
    let mut kl_pm = 0.0;
    let mut kl_qm = 0.0;
    for i in 0..5 {
        let pi = p[i].max(1e-12);
        let qi = q[i].max(1e-12);
        let mi = 0.5 * (pi + qi);
        kl_pm += pi * (pi / mi).log2();
        kl_qm += qi * (qi / mi).log2();
    }
    0.5 * (kl_pm + kl_qm)
}
