use std::collections::HashSet;

use crate::domain::ProfileFeatures;
use crate::engine::features::sparse_cosine;

/// Pillar 4: Multi-Facet Semantic & Interest Resonance (Soft Optimal Transport / Chamfer Max-Sim).
///
/// Instead of collapsing a multi-interest user into one muddy mean vector, we compare
/// each user's k topic clusters via weighted bidirectional max-similarity:
///   S_sem(u, v) = 0.5 * sum_i w_i * max_j cos(a_i, b_j)
///               + 0.5 * sum_j v_j * max_i cos(b_j, a_i)
pub fn score_semantic(a: &ProfileFeatures, b: &ProfileFeatures) -> (f64, Vec<String>, String) {
    if a.topic_clusters.is_empty() || b.topic_clusters.is_empty() {
        return (
            0.35,
            Vec::new(),
            "Limited topic signal available across public posts.".to_string(),
        );
    }

    let mut ab_sum = 0.0;
    for ca in &a.topic_clusters {
        let best = b
            .topic_clusters
            .iter()
            .map(|cb| sparse_cosine(&ca.terms, &cb.terms))
            .fold(0.0_f64, f64::max);
        ab_sum += ca.weight * best;
    }

    let mut ba_sum = 0.0;
    for cb in &b.topic_clusters {
        let best = a
            .topic_clusters
            .iter()
            .map(|ca| sparse_cosine(&cb.terms, &ca.terms))
            .fold(0.0_f64, f64::max);
        ba_sum += cb.weight * best;
    }

    // Raw sparse cosine over short social posts sits lower than dense LLM embeddings;
    // apply a concave square-root lift so genuine multi-topic overlap maps cleanly into [0, 1].
    let raw_ot = 0.5 * (ab_sum + ba_sum);
    let score = (raw_ot.sqrt() * 1.15).clamp(0.0, 1.0);

    // Extract concrete shared obsessions across top keywords & cluster terms
    let set_b: HashSet<&str> = b.top_keywords.iter().map(|s| s.as_str()).collect();
    let mut shared: Vec<String> = a
        .top_keywords
        .iter()
        .filter(|k| set_b.contains(k.as_str()))
        .cloned()
        .collect();

    // Also pull top intersecting terms across best-matching cluster pairs
    if shared.len() < 4 {
        let mut extra: Vec<(String, f64)> = Vec::new();
        for ca in &a.topic_clusters {
            for cb in &b.topic_clusters {
                for (term, wa) in &ca.terms {
                    if let Some(wb) = cb.terms.get(term) {
                        if !shared.contains(term) {
                            extra.push((term.clone(), wa * wb));
                        }
                    }
                }
            }
        }
        extra.sort_by(|x, y| y.1.total_cmp(&x.1));
        for (term, _) in extra {
            if !shared.contains(&term) {
                shared.push(term);
                if shared.len() >= 5 {
                    break;
                }
            }
        }
    }

    let insight = if !shared.is_empty() {
        format!(
            "Strong topical gravity around {} — shared rabbit holes without being identical.",
            shared.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        )
    } else if score >= 0.45 {
        "Adjacent intellectual neighborhoods with overlapping vocabulary.".to_string()
    } else {
        "Mostly distinct interest clusters — high potential to introduce each other to new worlds."
            .to_string()
    };

    (score, shared, insight)
}
