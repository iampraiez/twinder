use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Whether a profile in the pool is a real user who uploaded their X Archive or a built-in sample persona.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    XArchive,
    Mock,
}

/// A single social post (used internally for seeded mock personas and local X archive tests).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialPost {
    pub id: String,
    pub text: String,
    pub created_at: DateTime<Utc>,
    pub is_reply: bool,
    pub is_repost: bool,
    pub likes: u64,
    pub replies: u64,
    pub reposts: u64,
}

/// A followed account edge (handle or SHA-256 hash of accountId for zero-knowledge graph matching).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FollowEdge {
    pub handle: String,
    #[serde(default = "default_follow_degree")]
    pub followers_count: u64,
}

fn default_follow_degree() -> u64 {
    1_200
}

/// Raw social profile (used only for generating seeded sample fingerprints).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialProfile {
    pub handle: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub platform: Platform,
    pub followers_count: u64,
    pub following_count: u64,
    pub posts: Vec<SocialPost>,
    pub following: Vec<FollowEdge>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Privacy-first mathematical fingerprint synced from the user's browser (~4 KB).
/// Contains ZERO raw tweets — only derived psycholinguistic, semantic, circadian, and hashed graph signals.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFingerprint {
    pub handle: String,
    pub display_name: String,
    #[serde(default)]
    pub bio: String,
    pub platform: Platform,
    pub post_count: usize,
    #[serde(default)]
    pub joined_at: DateTime<Utc>,
    pub features: ProfileFeatures,
    /// Zero-knowledge SHA-256 hashes of followed X account IDs (or sample handles for demos).
    #[serde(default)]
    pub following: Vec<FollowEdge>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Lightweight summary returned by GET /api/profiles and embedded in MatchReport.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub handle: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub platform: Platform,
    pub post_count: usize,
    pub followers_count: u64,
    pub tags: Vec<String>,
}

impl From<&UserFingerprint> for ProfileSummary {
    fn from(fp: &UserFingerprint) -> Self {
        Self {
            handle: fp.handle.clone(),
            display_name: fp.display_name.clone(),
            bio: fp.bio.clone(),
            avatar_url: None,
            platform: fp.platform,
            post_count: fp.post_count,
            followers_count: 0,
            tags: fp.tags.clone(),
        }
    }
}

/// Derived psychological, linguistic, semantic, and circadian features for a single user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileFeatures {
    pub handle: String,
    pub original_post_count: usize,
    pub total_word_count: usize,
    /// Pillar 1: 9 Pennebaker-Ireland function-word proportions + writing cadence.
    pub lsm_rates: [f64; 9],
    /// Estimated proportion of English function words (0..1); low values gracefully down-weight English LSM.
    pub english_signal: f64,
    pub avg_post_length: f64,
    pub reply_ratio: f64,
    pub exclamation_rate: f64,
    pub question_rate: f64,
    pub lowercase_ratio: f64,
    /// Pillar 2: Big Five (OCEAN) + Interpersonal Circumplex (Warmth, Dominance) in [0, 1].
    pub openness: f64,
    pub conscientiousness: f64,
    pub extraversion: f64,
    pub agreeableness: f64,
    pub neuroticism: f64,
    pub warmth: f64,
    pub dominance: f64,
    /// Pillar 3: Schwartz circumplex angle (radians) + 5 Moral Foundations probability distribution.
    pub schwartz_angle_rad: f64,
    pub schwartz_openness_axis: f64,
    pub schwartz_transcendence_axis: f64,
    pub moral_foundations: [f64; 5],
    /// Pillar 4: Multi-facet interest clusters.
    pub topic_clusters: Vec<TopicCluster>,
    pub top_keywords: Vec<String>,
    /// Pillar 5: Normalized 24-hour UTC posting probability histogram.
    pub circadian_24h: [f64; 24],
    pub posts_per_day: f64,
    pub peak_hour_utc: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicCluster {
    pub label: String,
    pub weight: f64,
    pub terms: HashMap<String, f64>,
}
