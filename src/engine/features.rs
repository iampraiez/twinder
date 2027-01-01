use std::collections::{HashMap, HashSet};

use crate::domain::{ProfileFeatures, SocialProfile, TopicCluster};

/// Pennebaker & Ireland (2011) 9 core function-word categories for Linguistic Style Matching.
pub const LSM_CATEGORIES: [&[&str]; 9] = [
    // 0. Personal pronouns
    &[
        "i", "me", "my", "mine", "myself", "you", "your", "yours", "yourself", "we", "us", "our",
        "ours", "he", "him", "his", "she", "her", "hers", "they", "them", "their", "theirs",
    ],
    // 1. Impersonal pronouns
    &[
        "it", "its", "itself", "this", "that", "these", "those", "something", "anything",
        "nothing", "everything", "someone", "anyone", "everyone", "who", "what", "which", "whose",
    ],
    // 2. Articles
    &["a", "an", "the"],
    // 3. Prepositions
    &[
        "to", "of", "in", "for", "on", "with", "at", "by", "from", "about", "into", "through",
        "during", "before", "after", "above", "below", "between", "under", "over", "without",
        "within", "around", "against", "across",
    ],
    // 4. Auxiliary verbs
    &[
        "am", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do",
        "does", "did", "will", "would", "shall", "should", "can", "could", "may", "might", "must",
    ],
    // 5. High-frequency adverbs
    &[
        "very", "really", "just", "so", "too", "quite", "almost", "already", "still", "always",
        "never", "often", "sometimes", "actually", "literally", "basically", "honestly", "mostly",
        "probably", "definitely", "maybe", "perhaps", "now", "then", "here", "there",
    ],
    // 6. Conjunctions
    &[
        "and", "but", "or", "nor", "so", "yet", "because", "although", "though", "while", "if",
        "unless", "until", "since", "whereas", "whether", "however", "therefore",
    ],
    // 7. Negations
    &[
        "no", "not", "never", "none", "nobody", "nothing", "neither", "nowhere", "cant", "cannot",
        "dont", "doesnt", "didnt", "wont", "wouldnt", "isnt", "arent", "wasnt", "werent", "havent",
        "hasnt", "shouldnt", "couldnt",
    ],
    // 8. Quantifiers
    &[
        "all", "some", "many", "much", "most", "few", "several", "enough", "more", "less", "least",
        "every", "each", "both", "half", "whole", "lot", "lots", "tons", "plenty", "any",
    ],
];

const STOPWORDS: &[&str] = &[
    "the", "and", "for", "that", "this", "with", "you", "your", "are", "was", "were", "have",
    "has", "had", "not", "but", "from", "they", "them", "their", "what", "when", "where", "who",
    "why", "how", "all", "just", "like", "about", "into", "out", "over", "than", "then", "too",
    "very", "can", "will", "would", "could", "should", "been", "being", "more", "most", "some",
    "one", "two", "also", "only", "even", "still", "now", "here", "there", "really", "actually",
    "literally", "people", "think", "know", "make", "time", "good", "great", "much", "want",
    "need", "going", "thing", "things", "because", "while", "after", "before", "https", "http",
    "www", "com", "dont", "cant", "wont", "its", "ive", "youre", "thats", "im", "rt", "via",
];

// Psycholinguistic lexicons for Big Five, Interpersonal Circumplex, Schwartz Values, and Moral Foundations.
const OPENNESS_WORDS: &[&str] = &[
    "idea", "ideas", "design", "art", "music", "film", "cinema", "philosophy", "theory", "curious",
    "wonder", "explore", "aesthetic", "creative", "experiment", "novel", "poetry", "architecture",
    "science", "abstract", "cosmos", "weird", "surreal", "imagine", "invent", "craft", "essay",
    "books", "reading", "taste", "minimal", "synthesis", "paradigm", "nuance", "metaphor",
];

const CONSCIENTIOUS_WORDS: &[&str] = &[
    "ship", "shipped", "build", "built", "plan", "planning", "focus", "discipline", "system",
    "systems", "schedule", "routine", "habit", "finish", "finished", "deadline", "quality",
    "metric", "benchmark", "architecture", "clean", "tested", "reliable", "process", "checklist",
    "iterate", "progress", "craftsmanship", "consistent", "structured", "goal", "goals",
];

const EXTRAVERSION_WORDS: &[&str] = &[
    "friends", "party", "hangout", "coffee", "dinner", "weekend", "everyone", "folks", "yall",
    "excited", "amazing", "love", "awesome", "fun", "lol", "lmao", "haha", "wild", "crazy",
    "vibe", "vibes", "meetup", "concert", "crowd", "energy", "chat", "talk", "talking",
];

const WARMTH_WORDS: &[&str] = &[
    "thank", "thanks", "grateful", "appreciate", "kind", "kindness", "gentle", "warm", "sweet",
    "congrats", "proud", "happy", "glad", "lovely", "beautiful", "welcome", "support", "care",
    "caring", "empathy", "friend", "friends", "together", "helpful", "cheers", "hug", "love",
];

const HOSTILITY_WORDS: &[&str] = &[
    "stupid", "idiot", "dumb", "trash", "garbage", "awful", "terrible", "pathetic", "clown",
    "fraud", "hate", "annoying", "worst", "nonsense", "ridiculous", "delusional", "mid", "ratio",
];

const DOMINANCE_WORDS: &[&str] = &[
    "must", "never", "always", "obviously", "clearly", "wrong", "stop", "listen", "truth",
    "fact", "facts", "unpopular", "opinion", "actually", "hard", "take", "thread", "rule",
    "rules", "win", "winning", "lead", "command", "demand", "insist", "proven", "reality",
];

const YIELDING_WORDS: &[&str] = &[
    "maybe", "perhaps", "might", "wondering", "curious", "anyone", "thoughts", "recommend",
    "suggestions", "please", "sorry", "honestly", "idk", "unsure", "learning", "trying", "ask",
];

const NEUROTICISM_WORDS: &[&str] = &[
    "anxious", "anxiety", "stress", "stressed", "overwhelmed", "tired", "exhausted", "burnout",
    "worried", "worry", "scared", "panic", "chaos", "spiral", "spiraling", "doom", "ugh",
    "screaming", "crying", "insomnia", "awake", "help", "pain", "rough", "struggling", "dread",
];

// Schwartz Value Axes:
const VAL_OPENNESS_CHANGE: &[&str] = &[
    "freedom", "independent", "explore", "adventure", "new", "future", "experiment", "rebel",
    "create", "novel", "curious", "change", "disrupt", "play", "spontaneous", "art", "travel",
];
const VAL_CONSERVATION: &[&str] = &[
    "tradition", "family", "duty", "home", "stability", "safe", "safety", "respect", "classic",
    "heritage", "order", "discipline", "loyalty", "roots", "reliable", "steady", "protect",
];
const VAL_TRANSCENDENCE: &[&str] = &[
    "community", "empathy", "justice", "fair", "fairness", "kindness", "open", "accessible",
    "climate", "earth", "nature", "equality", "care", "public", "shared", "humanity", "help",
];
const VAL_ENHANCEMENT: &[&str] = &[
    "growth", "revenue", "scale", "founder", "startup", "win", "status", "ambition", "wealth",
    "elite", "top", "best", "hustle", "leverage", "optimize", "compete", "market", "capital",
];

// Moral Foundations (Care, Fairness, Loyalty, Authority, Sanctity)
const MFT_LEXICONS: [&[&str]; 5] = [
    // Care
    &["care", "kind", "empathy", "gentle", "hurt", "harm", "protect", "safe", "heal", "support", "love"],
    // Fairness
    &["fair", "fairness", "equal", "equality", "justice", "honest", "transparent", "rights", "merit", "bias"],
    // Loyalty
    &["team", "community", "loyal", "loyalty", "together", "crew", "family", "belong", "solidarity", "ours"],
    // Authority
    &["order", "rules", "respect", "leader", "leadership", "tradition", "standard", "discipline", "duty", "law"],
    // Sanctity
    &["pure", "clean", "sacred", "soul", "spirit", "beauty", "craft", "noble", "dignity", "integrity", "grace"],
];

fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for raw in text.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '#') {
        let cleaned = raw.trim_matches('\'').to_lowercase();
        if cleaned.is_empty() || cleaned.starts_with("http") {
            continue;
        }
        let no_apos = cleaned.replace('\'', "");
        if !no_apos.is_empty() {
            tokens.push(no_apos);
        }
    }
    tokens
}

fn count_hits(tokens: &[String], lexicon: &[&str]) -> usize {
    let set: HashSet<&str> = lexicon.iter().copied().collect();
    tokens.iter().filter(|t| set.contains(t.as_str())).count()
}

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// Extract all quantitative psychological, linguistic, semantic, and circadian features
/// from a raw SocialProfile.
pub fn extract_features(profile: &SocialProfile) -> ProfileFeatures {
    // Separate original authored text (original posts + replies) from reposts to prevent RT pollution.
    let authored_posts: Vec<_> = profile.posts.iter().filter(|p| !p.is_repost).collect();
    let all_posts: Vec<_> = profile.posts.iter().collect();

    let mut authored_tokens: Vec<String> = Vec::new();
    let mut total_chars = 0usize;
    let mut reply_count = 0usize;
    let mut exclamation_posts = 0usize;
    let mut question_posts = 0usize;
    let mut lowercase_posts = 0usize;

    for post in &authored_posts {
        let toks = tokenize(&post.text);
        authored_tokens.extend(toks);
        total_chars += post.text.chars().count();
        if post.is_reply {
            reply_count += 1;
        }
        if post.text.contains('!') {
            exclamation_posts += 1;
        }
        if post.text.contains('?') {
            question_posts += 1;
        }
        let alpha_chars: Vec<char> = post.text.chars().filter(|c| c.is_alphabetic()).collect();
        if !alpha_chars.is_empty() {
            let lower = alpha_chars.iter().filter(|c| c.is_lowercase()).count();
            if (lower as f64 / alpha_chars.len() as f64) > 0.94 {
                lowercase_posts += 1;
            }
        }
    }

    // Also include bio tokens lightly for sparse accounts
    let bio_tokens = tokenize(&profile.bio);
    let style_tokens = if authored_tokens.is_empty() {
        bio_tokens.clone()
    } else {
        authored_tokens.clone()
    };

    let n_words = style_tokens.len().max(1) as f64;
    let n_authored = authored_posts.len().max(1) as f64;

    // --- Pillar 1: Pennebaker-Ireland LSM rates ---
    let mut lsm_rates = [0.0; 9];
    let mut total_fn_rate = 0.0;
    for (i, cat) in LSM_CATEGORIES.iter().enumerate() {
        lsm_rates[i] = count_hits(&style_tokens, cat) as f64 / n_words;
        total_fn_rate += lsm_rates[i];
    }
    // Typical English prose has 35-55% function words; <12% strongly indicates non-English text.
    let english_signal = (total_fn_rate / 0.22).clamp(0.0, 1.0);

    let avg_post_length = if authored_posts.is_empty() {
        profile.bio.len() as f64
    } else {
        total_chars as f64 / n_authored
    };
    let reply_ratio = reply_count as f64 / n_authored;
    let exclamation_rate = exclamation_posts as f64 / n_authored;
    let question_rate = question_posts as f64 / n_authored;
    let lowercase_ratio = lowercase_posts as f64 / n_authored;

    // --- Pillar 2: Big Five (OCEAN) + Interpersonal Circumplex ---
    let unique_words: HashSet<&str> = style_tokens.iter().map(|s| s.as_str()).collect();
    let ttr = (unique_words.len() as f64 / n_words.powf(0.85)).clamp(0.0, 1.0);

    let open_rate = count_hits(&style_tokens, OPENNESS_WORDS) as f64 / n_words;
    let consc_rate = count_hits(&style_tokens, CONSCIENTIOUS_WORDS) as f64 / n_words;
    let extra_rate = count_hits(&style_tokens, EXTRAVERSION_WORDS) as f64 / n_words;
    let warm_rate = count_hits(&style_tokens, WARMTH_WORDS) as f64 / n_words;
    let host_rate = count_hits(&style_tokens, HOSTILITY_WORDS) as f64 / n_words;
    let dom_rate = count_hits(&style_tokens, DOMINANCE_WORDS) as f64 / n_words;
    let yield_rate = count_hits(&style_tokens, YIELDING_WORDS) as f64 / n_words;
    let neuro_rate = count_hits(&style_tokens, NEUROTICISM_WORDS) as f64 / n_words;

    let first_person_singular = count_hits(&style_tokens, &["i", "me", "my", "mine", "myself"]) as f64 / n_words;

    let openness = clamp01(0.32 + 0.35 * ttr + (open_rate * 12.0).min(0.45));
    let conscientiousness = clamp01(
        0.35 + (consc_rate * 14.0).min(0.42)
            + (1.0 - lowercase_ratio) * 0.14
            + (avg_post_length / 260.0).min(0.12),
    );
    let extraversion = clamp01(
        0.28 + (extra_rate * 14.0).min(0.36)
            + reply_ratio * 0.22
            + exclamation_rate * 0.18,
    );
    let agreeableness = clamp01(
        0.52 + (warm_rate * 14.0).min(0.38) - (host_rate * 18.0).min(0.42) + question_rate * 0.08,
    );
    let neuroticism = clamp01(
        0.22 + (neuro_rate * 16.0).min(0.50)
            + (first_person_singular * 3.0).min(0.20)
            + (host_rate * 8.0).min(0.15),
    );

    // Interpersonal Circumplex axes
    let warmth = clamp01(0.65 * agreeableness + 0.35 * extraversion);
    let broadcast_bias = 1.0 - reply_ratio;
    let dominance = clamp01(
        0.35 + (dom_rate * 14.0).min(0.35)
            - (yield_rate * 12.0).min(0.25)
            + (broadcast_bias - 0.5) * 0.22
            - question_rate * 0.18,
    );

    // --- Pillar 3: Schwartz Values Circumplex + Moral Foundations ---
    let mut all_tokens: Vec<String> = Vec::new();
    for post in &all_posts {
        all_tokens.extend(tokenize(&post.text));
    }
    all_tokens.extend(bio_tokens);
    let n_all = all_tokens.len().max(1) as f64;

    let v_open = count_hits(&all_tokens, VAL_OPENNESS_CHANGE) as f64 / n_all;
    let v_cons = count_hits(&all_tokens, VAL_CONSERVATION) as f64 / n_all;
    let v_tran = count_hits(&all_tokens, VAL_TRANSCENDENCE) as f64 / n_all;
    let v_enha = count_hits(&all_tokens, VAL_ENHANCEMENT) as f64 / n_all;

    let schwartz_openness_axis = ((v_open - v_cons) * 35.0).clamp(-1.0, 1.0);
    let schwartz_transcendence_axis = ((v_tran - v_enha) * 35.0).clamp(-1.0, 1.0);
    let schwartz_angle_rad = schwartz_transcendence_axis.atan2(schwartz_openness_axis);

    // Moral foundations probability distribution (with Laplace smoothing alpha = 0.5)
    let mut mft_counts = [0.5_f64; 5];
    for (i, lex) in MFT_LEXICONS.iter().enumerate() {
        mft_counts[i] += count_hits(&all_tokens, lex) as f64;
    }
    let mft_sum: f64 = mft_counts.iter().sum();
    let mut moral_foundations = [0.2; 5];
    for i in 0..5 {
        moral_foundations[i] = mft_counts[i] / mft_sum;
    }

    // --- Pillar 4: Multi-Facet Topic Clusters ---
    let (topic_clusters, top_keywords) = build_topic_clusters(profile);

    // --- Pillar 5: Circadian 24-hour UTC Histogram ---
    let mut hour_counts = [0.0_f64; 24];
    let mut min_ts = i64::MAX;
    let mut max_ts = i64::MIN;
    for post in &all_posts {
        let hour = chrono::Timelike::hour(&post.created_at) as usize;
        hour_counts[hour % 24] += 1.0;
        let ts = post.created_at.timestamp();
        min_ts = min_ts.min(ts);
        max_ts = max_ts.max(ts);
    }
    let total_h: f64 = hour_counts.iter().sum();
    let mut circadian_24h = [1.0 / 24.0; 24];
    let mut peak_hour_utc = 12usize;
    if total_h > 0.0 {
        let mut best_val = -1.0;
        for h in 0..24 {
            circadian_24h[h] = hour_counts[h] / total_h;
            if circadian_24h[h] > best_val {
                best_val = circadian_24h[h];
                peak_hour_utc = h;
            }
        }
    }
    let span_days = if max_ts > min_ts {
        ((max_ts - min_ts) as f64 / 86_400.0).max(1.0)
    } else {
        1.0
    };
    let posts_per_day = all_posts.len() as f64 / span_days;

    ProfileFeatures {
        handle: profile.handle.clone(),
        original_post_count: authored_posts.len(),
        total_word_count: style_tokens.len(),
        lsm_rates,
        english_signal,
        avg_post_length,
        reply_ratio,
        exclamation_rate,
        question_rate,
        lowercase_ratio,
        openness,
        conscientiousness,
        extraversion,
        agreeableness,
        neuroticism,
        warmth,
        dominance,
        schwartz_angle_rad,
        schwartz_openness_axis,
        schwartz_transcendence_axis,
        moral_foundations,
        topic_clusters,
        top_keywords,
        circadian_24h,
        posts_per_day,
        peak_hour_utc,
    }
}

fn build_topic_clusters(profile: &SocialProfile) -> (Vec<TopicCluster>, Vec<String>) {
    let stops: HashSet<&str> = STOPWORDS.iter().copied().collect();
    let mut global_counts: HashMap<String, usize> = HashMap::new();
    let mut post_vecs: Vec<HashMap<String, f64>> = Vec::new();

    // Build per-post normalized TF vectors (including bio as a weighted anchor document)
    let mut docs: Vec<String> = profile.posts.iter().map(|p| p.text.clone()).collect();
    if !profile.bio.is_empty() {
        docs.push(profile.bio.clone());
    }
    for tag in &profile.tags {
        docs.push(tag.clone());
    }

    for doc in &docs {
        let mut vec: HashMap<String, f64> = HashMap::new();
        for tok in tokenize(doc) {
            let clean = tok.trim_start_matches('#');
            if clean.len() < 3 || stops.contains(clean) || clean.chars().all(|c| c.is_numeric()) {
                continue;
            }
            *vec.entry(clean.to_string()).or_insert(0.0) += 1.0;
            *global_counts.entry(clean.to_string()).or_insert(0) += 1;
        }
        if !vec.is_empty() {
            let norm: f64 = vec.values().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
            for v in vec.values_mut() {
                *v /= norm;
            }
            post_vecs.push(vec);
        }
    }

    // Greedy multi-facet clustering (up to 4 distinct topic centroids per user)
    let max_clusters = 4usize;
    let mut centroids: Vec<(HashMap<String, f64>, usize)> = Vec::new();

    for pvec in post_vecs {
        let mut best_idx = None;
        let mut best_sim = 0.0;
        for (i, (cvec, _)) in centroids.iter().enumerate() {
            let sim = sparse_cosine(&pvec, cvec);
            if sim > best_sim {
                best_sim = sim;
                best_idx = Some(i);
            }
        }
        if best_sim >= 0.14 || centroids.len() >= max_clusters {
            let idx = best_idx.unwrap_or(0);
            let (cvec, cnt) = &mut centroids[idx];
            for (k, v) in pvec {
                *cvec.entry(k).or_insert(0.0) += v;
            }
            *cnt += 1;
        } else {
            centroids.push((pvec, 1));
        }
    }

    let total_assigned: usize = centroids.iter().map(|(_, c)| *c).sum::<usize>().max(1);
    let mut clusters: Vec<TopicCluster> = centroids
        .into_iter()
        .map(|(mut terms, cnt)| {
            let norm: f64 = terms.values().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
            for v in terms.values_mut() {
                *v /= norm;
            }
            let mut ranked: Vec<(&String, &f64)> = terms.iter().collect();
            ranked.sort_by(|a, b| b.1.total_cmp(a.1));
            let label = ranked
                .iter()
                .take(2)
                .map(|(k, _)| (*k).clone())
                .collect::<Vec<_>>()
                .join(" · ");
            TopicCluster {
                label: if label.is_empty() {
                    "general".to_string()
                } else {
                    label
                },
                weight: cnt as f64 / total_assigned as f64,
                terms,
            }
        })
        .collect();

    clusters.sort_by(|a, b| b.weight.total_cmp(&a.weight));

    let mut ranked_global: Vec<(String, usize)> = global_counts.into_iter().collect();
    ranked_global.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let top_keywords: Vec<String> = ranked_global.into_iter().take(10).map(|(k, _)| k).collect();

    (clusters, top_keywords)
}

pub fn sparse_cosine(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let (small, large) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut dot = 0.0;
    for (k, v) in small {
        if let Some(bv) = large.get(k) {
            dot += v * bv;
        }
    }
    let na: f64 = a.values().map(|v| v * v).sum::<f64>().sqrt();
    let nb: f64 = b.values().map(|v| v * v).sum::<f64>().sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        (dot / (na * nb)).clamp(0.0, 1.0)
    }
}
