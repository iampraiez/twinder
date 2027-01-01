use crate::domain::{CompatibilityMode, ProfileFeatures};

/// Pillar 2: Big Five (OCEAN) + Carson Interpersonal Circumplex (Warmth x Dominance).
///
/// Psychological rules implemented mathematically:
/// 1. Correspondence (Similarity): Openness, Conscientiousness, Warmth thrive on similarity.
/// 2. Reciprocity (Complementarity): Dominance on the Interpersonal Circumplex thrives on balance
///    (D_a + D_b ≈ 1.0), avoiding two dominant broadcasters clashing for control.
/// 3. Asymmetric Emotional Stability Penalty: Two calm users harmonize; two volatile users amplify friction.
pub fn score_personality(
    a: &ProfileFeatures,
    b: &ProfileFeatures,
    mode: CompatibilityMode,
) -> (f64, String) {
    let open_sim = 1.0 - (a.openness - b.openness).abs();
    let consc_sim = 1.0 - (a.conscientiousness - b.conscientiousness).abs();
    let warmth_sim = 1.0 - (a.warmth - b.warmth).abs();
    let warmth_floor = (a.warmth + b.warmth) / 2.0;

    // Carson Complementarity on Dominance: peaks when D_a + D_b == 1.0
    let dom_comp = (1.0 - (a.dominance + b.dominance - 1.0).abs()).clamp(0.0, 1.0);

    // Asymmetric Neuroticism / Stability rule
    let avg_neuro = (a.neuroticism + b.neuroticism) / 2.0;
    let diff_neuro = (a.neuroticism - b.neuroticism).abs();
    let stability = (1.0 - avg_neuro * (0.60 + 0.40 * diff_neuro)).clamp(0.0, 1.0);

    let score = match mode {
        CompatibilityMode::Romance => {
            // Romance rewards Dominance complementarity, Warmth similarity, Emotional Stability, and Openness/Conscientiousness match.
            0.22 * dom_comp
                + 0.22 * (0.65 * warmth_sim + 0.35 * warmth_floor)
                + 0.24 * stability
                + 0.16 * open_sim
                + 0.16 * consc_sim
        }
        CompatibilityMode::Friendship => {
            // Friendship prioritizes Warmth similarity, shared Extraversion pacing, Openness, and easygoing stability.
            let extra_sim = 1.0 - (a.extraversion - b.extraversion).abs();
            0.30 * (0.70 * warmth_sim + 0.30 * warmth_floor)
                + 0.22 * extra_sim
                + 0.20 * open_sim
                + 0.16 * stability
                + 0.12 * dom_comp
        }
        CompatibilityMode::Intellectual => {
            // Intellectual mode heavily weights shared high Openness + Conscientiousness, and tolerates assertive sparring!
            let high_open_bonus = (a.openness + b.openness) / 2.0;
            let sparring_balance = 0.55 * dom_comp + 0.45 * (1.0 - (a.dominance - b.dominance).abs());
            0.34 * (0.55 * open_sim + 0.45 * high_open_bonus)
                + 0.24 * consc_sim
                + 0.22 * sparring_balance
                + 0.20 * stability
        }
    }
    .clamp(0.0, 1.0);

    let insight = if dom_comp >= 0.78 && warmth_sim >= 0.75 {
        "Classic Interpersonal Circumplex fit: aligned warmth with balanced conversational lead/follow energy."
            .to_string()
    } else if a.dominance > 0.65 && b.dominance > 0.65 {
        "Two strong, assertive voices — electric for debates, though both may vie to steer the conversation."
            .to_string()
    } else if stability >= 0.78 {
        "Grounded emotional stability with low friction and steady communication tone.".to_string()
    } else {
        "Noticeable temperament contrast across openness, pacing, or emotional expressiveness."
            .to_string()
    };

    (score, insight)
}
