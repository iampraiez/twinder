pub mod circadian;
pub mod features;
pub mod graph;
pub mod lsm;
pub mod personality;
pub mod semantic;
pub mod values;

use crate::domain::{
    CircumplexPoint, CompatibilityMode, MatchReport, PillarScore, ProfileFeatures, ProfileSummary,
    SocialProfile, UserFingerprint,
};

pub use features::extract_features;

/// Build a UserFingerprint from a raw SocialProfile (used for seeded sample personas & tests).
pub fn fingerprint_from_profile(profile: &SocialProfile) -> UserFingerprint {
    let features = extract_features(profile);
    UserFingerprint {
        handle: profile.handle.clone(),
        display_name: profile.display_name.clone(),
        bio: profile.bio.clone(),
        platform: profile.platform,
        post_count: profile.posts.len(),
        joined_at: chrono::Utc::now(),
        features,
        following: profile.following.clone(),
        tags: profile.tags.clone(),
    }
}

/// Compute a full calibrated 6-pillar compatibility report between two UserFingerprints.
pub fn compute_match_fingerprints(
    fp_a: &UserFingerprint,
    fp_b: &UserFingerprint,
    mode: CompatibilityMode,
) -> MatchReport {
    let feat_a = &fp_a.features;
    let feat_b = &fp_b.features;

    let (s_lsm, insight_lsm) = lsm::score_lsm(feat_a, feat_b);
    let (s_pers, insight_pers) = personality::score_personality(feat_a, feat_b, mode);
    let (s_val, insight_val) = values::score_values(feat_a, feat_b);
    let (s_sem, shared_obsessions, insight_sem) = semantic::score_semantic(feat_a, feat_b);
    let (s_circ, peak_overlap_hours_utc, insight_circ) = circadian::score_circadian(feat_a, feat_b);
    let (s_graph, graph_avail, shared_follows_count, insight_graph) =
        graph::score_social_graph(&fp_a.following, &fp_b.following);

    let lsm_avail = feat_a.english_signal >= 0.25 && feat_b.english_signal >= 0.25;
    let base_w = mode.base_weights();
    let avail = [lsm_avail, true, true, true, true, graph_avail];
    let raw_scores = [s_lsm, s_pers, s_val, s_sem, s_circ, s_graph];

    // Dynamic weight renormalization when any pillar (e.g. Social Graph) is unavailable
    let active_weight_sum: f64 = base_w
        .iter()
        .zip(avail.iter())
        .filter(|(_, a)| **a)
        .map(|(w, _)| *w)
        .sum::<f64>()
        .max(1e-9);

    let mut eff_w = [0.0; 6];
    let mut raw_composite = 0.0;
    for i in 0..6 {
        if avail[i] {
            eff_w[i] = base_w[i] / active_weight_sum;
            raw_composite += eff_w[i] * raw_scores[i];
        }
    }

    // Bayesian Confidence Shrinkage: alpha = n_min / (n_min + 12)
    // Protects very sparse accounts (1-5 posts) while letting 12-200+ post accounts express full signal.
    let n_min = feat_a
        .original_post_count
        .min(feat_b.original_post_count) as f64;
    let alpha = n_min / (n_min + 12.0);
    let prior = 0.56;
    let shrunk = alpha * raw_composite + (1.0 - alpha) * prior;

    // Calibrated logistic percentile mapping so random pairs average ~58-62 and truly rare matches hit 90-98
    let calibrated = calibrate_score(shrunk);
    let overall_score = (calibrated * 100.0).clamp(1.0, 99.6);
    let raw_score = (raw_composite * 100.0).clamp(0.0, 100.0);

    let (grade, tier_label) = grade_from_score(overall_score);
    let (archetype, archetype_summary) =
        assign_archetype(mode, raw_scores, feat_a, feat_b, &shared_obsessions);

    let confidence_label = if n_min >= 40.0 {
        format!("High confidence · {}+ posts", n_min as usize)
    } else if n_min >= 15.0 {
        format!("Moderate data · {}+ posts", n_min as usize)
    } else {
        format!("Limited data · {} posts", n_min as usize)
    };

    let pillars = vec![
        PillarScore {
            id: "lsm".into(),
            name: "Linguistic Style (LSM)".into(),
            score: round1(s_lsm * 100.0),
            effective_weight: round3(eff_w[0]),
            available: lsm_avail,
            theory: "Pennebaker & Ireland 9-category function-word synchrony + cadence".into(),
            insight: if lsm_avail {
                insight_lsm
            } else {
                "Non-English or ultra-brief text detected — English LSM weight redistributed cleanly across other pillars.".into()
            },
        },
        PillarScore {
            id: "personality".into(),
            name: "Personality & Circumplex".into(),
            score: round1(s_pers * 100.0),
            effective_weight: round3(eff_w[1]),
            available: true,
            theory: "Big Five (OCEAN) + Carson Warmth similarity & Dominance complementarity".into(),
            insight: insight_pers,
        },
        PillarScore {
            id: "values".into(),
            name: "Values & Worldview".into(),
            score: round1(s_val * 100.0),
            effective_weight: round3(eff_w[2]),
            available: true,
            theory: "Schwartz Value Circumplex angle + Moral Foundations Jensen-Shannon distance"
                .into(),
            insight: insight_val,
        },
        PillarScore {
            id: "semantic".into(),
            name: "Interest Resonance".into(),
            score: round1(s_sem * 100.0),
            effective_weight: round3(eff_w[3]),
            available: true,
            theory: "Soft Optimal Transport (bidirectional max-sim) over multi-facet topic clusters"
                .into(),
            insight: insight_sem,
        },
        PillarScore {
            id: "circadian".into(),
            name: "Circadian Rhythm".into(),
            score: round1(s_circ * 100.0),
            effective_weight: round3(eff_w[4]),
            available: true,
            theory: "24-hour Circular Earth Mover's Distance (Wasserstein-1) + cadence".into(),
            insight: insight_circ,
        },
        PillarScore {
            id: "graph".into(),
            name: "Social Graph Homophily".into(),
            score: round1(s_graph * 100.0),
            effective_weight: round3(eff_w[5]),
            available: graph_avail,
            theory: "Adamic-Adar niche-weighted overlap + Jaccard coefficient".into(),
            insight: insight_graph,
        },
    ];

    let (chemistry_highlights, friction_points) = build_evidence(
        raw_scores,
        graph_avail,
        feat_a,
        feat_b,
        &shared_obsessions,
        shared_follows_count,
        &peak_overlap_hours_utc,
    );

    MatchReport {
        mode,
        user_a: ProfileSummary::from(fp_a),
        user_b: ProfileSummary::from(fp_b),
        overall_score: round1(overall_score),
        raw_score: round1(raw_score),
        grade: grade.to_string(),
        tier_label: tier_label.to_string(),
        archetype,
        archetype_summary,
        confidence: round3(alpha),
        confidence_label,
        pillars,
        shared_obsessions,
        peak_overlap_hours_utc,
        chemistry_highlights,
        friction_points,
        circumplex: (
            CircumplexPoint {
                handle: fp_a.handle.clone(),
                warmth: round3(feat_a.warmth),
                dominance: round3(feat_a.dominance),
                openness: round3(feat_a.openness),
                stability: round3(1.0 - feat_a.neuroticism),
            },
            CircumplexPoint {
                handle: fp_b.handle.clone(),
                warmth: round3(feat_b.warmth),
                dominance: round3(feat_b.dominance),
                openness: round3(feat_b.openness),
                stability: round3(1.0 - feat_b.neuroticism),
            },
        ),
        circadian_a: feat_a.circadian_24h,
        circadian_b: feat_b.circadian_24h,
    }
}

fn calibrate_score(shrunk: f64) -> f64 {
    // Stretches the natural [0.42 .. 0.86] composite band smoothly into [0.22 .. 0.97]
    let z = (shrunk - 0.60) * 7.2;
    let sig = 1.0 / (1.0 + (-z).exp());
    (0.18 + 0.81 * sig).clamp(0.05, 0.995)
}

fn grade_from_score(score: f64) -> (&'static str, &'static str) {
    if score >= 94.0 {
        ("S+", "Rare Wavelength")
    } else if score >= 88.0 {
        ("S", "Electric Chemistry")
    } else if score >= 82.0 {
        ("A+", "Strong Resonance")
    } else if score >= 76.0 {
        ("A", "Natural Flow")
    } else if score >= 70.0 {
        ("B+", "Easy Banter")
    } else if score >= 62.0 {
        ("B", "Warm Potential")
    } else if score >= 52.0 {
        ("C+", "Interesting Friction")
    } else if score >= 42.0 {
        ("C", "Different Frequencies")
    } else {
        ("D", "Parallel Universes")
    }
}

fn assign_archetype(
    mode: CompatibilityMode,
    scores: [f64; 6],
    a: &ProfileFeatures,
    b: &ProfileFeatures,
    shared: &[String],
) -> (String, String) {
    let [lsm, pers, val, sem, circ, _] = scores;
    let dom_comp = 1.0 - (a.dominance + b.dominance - 1.0).abs();

    if lsm >= 0.78 && sem >= 0.60 && circ >= 0.72 {
        (
            "Same Brain, Same Timezone".into(),
            "You think in similar syntax, chase overlapping rabbit holes, and are awake at the same hours.".into(),
        )
    } else if mode == CompatibilityMode::Intellectual && a.openness > 0.60 && b.openness > 0.60 && sem >= 0.50 {
        (
            "Late-Night Sparring Partners".into(),
            "High curiosity meets deep topical gravity — built for 40-reply threads and traded book recs.".into(),
        )
    } else if dom_comp >= 0.80 && pers >= 0.74 {
        (
            "Spark & Anchor".into(),
            "Classic Interpersonal Circumplex balance: one naturally initiates momentum while the other grounds and deepens it.".into(),
        )
    } else if val >= 0.78 && lsm >= 0.72 {
        (
            "Quiet Wavelength".into(),
            "Aligned values and effortless phrasing — the kind of connection that feels immediately familiar.".into(),
        )
    } else if !shared.is_empty() && pers < 0.65 {
        (
            "Same Niche, Different Energy".into(),
            "You care about the same worlds, but approach them with noticeably different temperaments.".into(),
        )
    } else if circ >= 0.75 && lsm >= 0.68 {
        (
            "Timeline Co-Conspirators".into(),
            "Synced posting clocks and easy banter — natural mutuals who keep running into each other online.".into(),
        )
    } else {
        (
            "Curious Counterparts".into(),
            "Distinct voices with selective pockets of overlap — best when both enjoy contrasting viewpoints.".into(),
        )
    }
}

fn build_evidence(
    scores: [f64; 6],
    graph_avail: bool,
    a: &ProfileFeatures,
    b: &ProfileFeatures,
    shared_obsessions: &[String],
    shared_follows_count: usize,
    peak_hours: &[usize],
) -> (Vec<String>, Vec<String>) {
    let mut highlights = Vec::new();
    let mut frictions = Vec::new();

    if scores[0] >= 0.72 {
        highlights.push(format!(
            "Unconscious linguistic mirror: {:.0}% function-word and pacing alignment.",
            scores[0] * 100.0
        ));
    } else if scores[0] < 0.58 {
        frictions.push("Noticeably different writing rhythms and sentence structure.".into());
    }

    if !shared_obsessions.is_empty() {
        highlights.push(format!(
            "Shared topical anchors: {}.",
            shared_obsessions
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    } else {
        frictions.push("Few overlapping core topics across recent public posts.".into());
    }

    if !peak_hours.is_empty() && scores[4] >= 0.65 {
        let hrs = peak_hours
            .iter()
            .map(|h| format!("{:02}:00 UTC", h))
            .collect::<Vec<_>>()
            .join(", ");
        highlights.push(format!("Shared peak online window around {}.", hrs));
    } else if scores[4] < 0.52 {
        frictions.push("Offset active hours — conversations may skew asynchronous.".into());
    }

    if graph_avail && shared_follows_count > 0 {
        highlights.push(format!(
            "Private social graph overlap: {shared_follows_count} shared accounts followed."
        ));
    }

    if a.dominance > 0.62 && b.dominance > 0.62 {
        frictions.push("Both lean assertive/broadcast-first — debates can escalate quickly.".into());
    } else if scores[2] < 0.58 {
        frictions.push("Contrasting Schwartz value priorities may spark occasional worldview friction.".into());
    }

    if highlights.is_empty() {
        highlights.push("Balanced baseline across personality stability and conversational tone.".into());
    }
    if frictions.is_empty() {
        frictions.push("No major structural friction detected — mild differences keep things fresh.".into());
    }

    (highlights, frictions)
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FollowEdge, Platform, SocialPost};
    use chrono::{TimeZone, Utc};

    fn make_profile(handle: &str, texts: &[&str], hour_utc: u32, follows: &[(&str, u64)]) -> SocialProfile {
        let posts = texts
            .iter()
            .enumerate()
            .map(|(i, t)| SocialPost {
                id: format!("{handle}-{i}"),
                text: (*t).to_string(),
                created_at: Utc
                    .with_ymd_and_hms(2026, 12, 1 + (i as u32 % 28), hour_utc, 15, 0)
                    .unwrap(),
                is_reply: i % 3 == 0,
                is_repost: false,
                likes: 12,
                replies: 2,
                reposts: 1,
            })
            .collect();
        SocialProfile {
            handle: handle.to_string(),
            display_name: handle.to_string(),
            bio: "curious builder into rust design coffee cinema".to_string(),
            avatar_url: None,
            platform: Platform::Mock,
            followers_count: 500,
            following_count: follows.len() as u64,
            posts,
            following: follows
                .iter()
                .map(|(h, c)| FollowEdge {
                    handle: (*h).to_string(),
                    followers_count: *c,
                })
                .collect(),
            tags: vec!["rust".into(), "design".into()],
        }
    }

    #[test]
    fn identical_lsm_is_one() {
        let p = make_profile(
            "alice",
            &[
                "I really love building clean rust systems and reading essays about design and architecture.",
                "Honestly we should always explore curious ideas with kindness and empathy together.",
            ],
            22,
            &[],
        );
        let f = extract_features(&p);
        let (score, _) = lsm::score_lsm(&f, &f);
        assert!((score - 1.0).abs() < 1e-6, "expected 1.0, got {score}");
    }

    #[test]
    fn circular_emd_wraps_around_midnight() {
        let mut h23 = [0.0; 24];
        let mut h00 = [0.0; 24];
        let mut h11 = [0.0; 24];
        h23[23] = 1.0;
        h00[0] = 1.0;
        h11[11] = 1.0;

        let d_wrap = circadian::circular_emd_24h(&h23, &h00);
        let d_opp = circadian::circular_emd_24h(&h23, &h11);
        assert!((d_wrap - 1.0).abs() < 1e-6, "23:00 vs 00:00 should be 1h, got {d_wrap}");
        assert!((d_opp - 12.0).abs() < 1e-6, "23:00 vs 11:00 should be 12h, got {d_opp}");
    }

    #[test]
    fn missing_social_graph_renormalizes_weights_to_one() {
        let a = fingerprint_from_profile(&make_profile("a", &["Building rust apps with care and curiosity!"], 20, &[]));
        let b = fingerprint_from_profile(&make_profile("b", &["Exploring rust design systems and coffee."], 21, &[]));
        let report = compute_match_fingerprints(&a, &b, CompatibilityMode::Romance);
        let w_sum: f64 = report.pillars.iter().map(|p| p.effective_weight).sum();
        assert!((w_sum - 1.0).abs() < 0.01, "weights should sum to 1.0, got {w_sum}");
        assert!(!report.pillars[5].available);
    }

    #[test]
    fn zero_post_accounts_are_shrunk_to_the_prior() {
        let empty_a = fingerprint_from_profile(&make_profile("empty_a", &[], 12, &[]));
        let empty_b = fingerprint_from_profile(&make_profile("empty_b", &[], 12, &[]));
        let active = fingerprint_from_profile(&make_profile(
            "active",
            &[
                "I love building thoughtful systems and exploring curious ideas.",
                "We should make kind, reliable tools for everyone.",
            ],
            12,
            &[],
        ));

        let empty_pair =
            compute_match_fingerprints(&empty_a, &empty_b, CompatibilityMode::Friendship);
        let mixed_pair =
            compute_match_fingerprints(&empty_a, &active, CompatibilityMode::Friendship);

        assert_eq!(empty_pair.confidence, 0.0);
        assert_eq!(mixed_pair.confidence, 0.0);
        assert_eq!(empty_pair.overall_score, mixed_pair.overall_score);
    }

    #[test]
    fn adamic_adar_rewards_niche_shared_follows_more_than_celebrities() {
        let a_niche = make_profile("a1", &["hello"], 12, &[("indie_dev", 120)]);
        let b_niche = make_profile("b1", &["hello"], 12, &[("indie_dev", 120)]);
        let a_celeb = make_profile("a2", &["hello"], 12, &[("megaceleb", 50_000_000)]);
        let b_celeb = make_profile("b2", &["hello"], 12, &[("megaceleb", 50_000_000)]);

        let (s_niche, _, _, _) = graph::score_social_graph(&a_niche.following, &b_niche.following);
        let (s_celeb, _, _, _) = graph::score_social_graph(&a_celeb.following, &b_celeb.following);
        assert!(
            s_niche > s_celeb,
            "niche shared follow ({s_niche}) should outscore mega-celebrity ({s_celeb})"
        );
    }
}
