use serde::{Deserialize, Serialize};

use super::profile::ProfileSummary;

/// Compatibility lens that dynamically shifts the 6 pillar weights and Interpersonal Circumplex rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityMode {
    #[default]
    Romance,
    Friendship,
    Intellectual,
}

impl CompatibilityMode {
    /// Base weights for [LSM, Personality, Values, Interests, Circadian, SocialGraph].
    /// Always sums to 1.0 before dynamic renormalization for missing pillars.
    pub fn base_weights(self) -> [f64; 6] {
        match self {
            CompatibilityMode::Romance => [0.22, 0.26, 0.22, 0.12, 0.12, 0.06],
            CompatibilityMode::Friendship => [0.20, 0.16, 0.14, 0.24, 0.12, 0.14],
            CompatibilityMode::Intellectual => [0.18, 0.22, 0.20, 0.28, 0.06, 0.06],
        }
    }
}

/// Candidate pool strategy for "Find My Top 3 Matches".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CandidatePool {
    #[default]
    CommunityIndex,
    MyCircle,
    LiveSearch,
}

/// Score & explanation for a single mathematical pillar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PillarScore {
    pub id: String,
    pub name: String,
    pub score: f64,            // 0.0..=100.0
    pub effective_weight: f64, // 0.0..=1.0 after dynamic renormalization
    pub available: bool,
    pub theory: String,
    pub insight: String,
}

/// Coordinates on the 2D Interpersonal Circumplex (Warmth x Dominance) for plotting both users.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircumplexPoint {
    pub handle: String,
    pub warmth: f64,    // 0.0 (cold) .. 1.0 (warm)
    pub dominance: f64, // 0.0 (yielding) .. 1.0 (assertive)
    pub openness: f64,
    pub stability: f64, // 1.0 - neuroticism
}

/// Full calibrated 1v1 compatibility report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchReport {
    pub mode: CompatibilityMode,
    pub user_a: ProfileSummary,
    pub user_b: ProfileSummary,
    /// Calibrated 0.0..=100.0 score after Bayesian shrinkage and percentile curve.
    pub overall_score: f64,
    /// Raw uncalibrated weighted composite (0.0..=100.0) for transparency.
    pub raw_score: f64,
    pub grade: String,
    pub tier_label: String,
    pub archetype: String,
    pub archetype_summary: String,
    /// 0.0..=1.0 confidence based on minimum post volume across both users.
    pub confidence: f64,
    pub confidence_label: String,
    pub pillars: Vec<PillarScore>,
    pub shared_obsessions: Vec<String>,
    pub peak_overlap_hours_utc: Vec<usize>,
    pub chemistry_highlights: Vec<String>,
    pub friction_points: Vec<String>,
    pub circumplex: (CircumplexPoint, CircumplexPoint),
    pub circadian_a: [f64; 24],
    pub circadian_b: [f64; 24],
}

/// Response for POST /api/top-matches.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopMatchesResponse {
    pub mode: CompatibilityMode,
    pub pool: CandidatePool,
    pub subject: ProfileSummary,
    pub candidates_evaluated: usize,
    pub top_matches: Vec<MatchReport>,
}
