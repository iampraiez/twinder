use std::collections::HashMap;

use crate::domain::FollowEdge;

/// Pillar 6: Social Graph & Community Homophily (Adamic-Adar + Jaccard).
/// Works identically on zero-knowledge SHA-256 hashed X account IDs or sample handles!
pub fn score_social_graph(a: &[FollowEdge], b: &[FollowEdge]) -> (f64, bool, usize, String) {
    if a.is_empty() || b.is_empty() {
        return (
            0.0,
            false,
            0,
            "No following graph synced — weight redistributed cleanly across Pillars 1–5."
                .to_string(),
        );
    }

    let map_a: HashMap<String, u64> = a
        .iter()
        .map(|e| (e.handle.to_lowercase(), e.followers_count))
        .collect();
    let map_b: HashMap<String, u64> = b
        .iter()
        .map(|e| (e.handle.to_lowercase(), e.followers_count))
        .collect();

    let mut adamic_adar = 0.0_f64;
    let mut shared_count = 0usize;

    for (handle, fol_a) in &map_a {
        if let Some(fol_b) = map_b.get(handle) {
            let deg = (*fol_a).max(*fol_b).max(10) as f64;
            adamic_adar += 1.0 / (1.0 + deg).ln();
            shared_count += 1;
        }
    }

    let intersection = shared_count as f64;
    let union = (map_a.len() + map_b.len()) as f64 - intersection;
    let jaccard = if union > 0.0 { intersection / union } else { 0.0 };

    let aa_norm = adamic_adar / (adamic_adar + 0.65);
    let jaccard_lift = (jaccard * 3.0).min(1.0);
    let combined = (0.70 * aa_norm + 0.30 * jaccard_lift).clamp(0.0, 1.0);

    let insight = if shared_count > 0 {
        format!(
            "{shared_count} overlapping accounts in your private following graphs — strong niche community alignment."
        )
    } else {
        "Zero direct following overlap — you orbit completely different corners of X.".to_string()
    };

    (combined, true, shared_count, insight)
}
