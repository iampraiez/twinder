use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::domain::{FollowEdge, Platform, SocialPost, SocialProfile};
use crate::providers::{normalize_handle, ProviderError};

/// Parse an X/Twitter data archive `tweets.js` (and optional `following.js`) directly in Rust.
/// Supports both raw X export format (`window.YTD.tweets.part0 = [...]`) and plain JSON arrays.
pub fn parse_x_archive(
    handle: &str,
    display_name: Option<&str>,
    bio: Option<&str>,
    tweets_js: &str,
    following_js: Option<&str>,
) -> Result<SocialProfile, ProviderError> {
    let clean_handle = normalize_handle(handle);
    if clean_handle.is_empty() {
        return Err(ProviderError::Parse("Handle cannot be empty".into()));
    }

    let tweets_json = strip_ytd_prefix(tweets_js);
    let raw_items: Vec<Value> = serde_json::from_str(tweets_json)
        .map_err(|e| ProviderError::Parse(format!("Invalid tweets.js JSON: {e}")))?;

    let mut posts = Vec::with_capacity(raw_items.len().min(600));

    for (idx, item) in raw_items.iter().take(600).enumerate() {
        let obj = item.get("tweet").unwrap_or(item);
        let text = obj
            .get("full_text")
            .or_else(|| obj.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if text.is_empty() {
            continue;
        }

        let created_at = obj
            .get("created_at")
            .and_then(|v| v.as_str())
            .and_then(parse_x_timestamp)
            .unwrap_or_else(Utc::now);

        let is_repost = text.starts_with("RT @");
        let is_reply = obj
            .get("in_reply_to_status_id_str")
            .or_else(|| obj.get("in_reply_to_status_id"))
            .and_then(|v| v.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false)
            || text.starts_with('@');

        let likes = parse_num(obj.get("favorite_count"));
        let reposts = parse_num(obj.get("retweet_count"));
        let id = obj
            .get("id_str")
            .or_else(|| obj.get("id"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("x-{idx}"));

        posts.push(SocialPost {
            id,
            text: text.to_string(),
            created_at,
            is_reply,
            is_repost,
            likes,
            replies: 0,
            reposts,
        });
    }

    if posts.is_empty() {
        return Err(ProviderError::Parse(
            "No readable tweets found in uploaded archive".into(),
        ));
    }

    let mut following = Vec::new();
    if let Some(fjs) = following_js {
        if !fjs.trim().is_empty() {
            let fjson = strip_ytd_prefix(fjs);
            if let Ok(items) = serde_json::from_str::<Vec<Value>>(fjson) {
                for item in items.iter().take(500) {
                    let obj = item.get("following").unwrap_or(item);
                    if let Some(acc) = obj
                        .get("accountId")
                        .or_else(|| obj.get("handle"))
                        .and_then(|v| v.as_str())
                    {
                        following.push(FollowEdge {
                            handle: acc.to_lowercase(),
                            followers_count: 1_500,
                        });
                    }
                }
            }
        }
    }

    Ok(SocialProfile {
        handle: clean_handle.clone(),
        display_name: display_name
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(&clean_handle)
            .to_string(),
        bio: bio.unwrap_or("Imported from X Archive").to_string(),
        avatar_url: None,
        platform: Platform::XArchive,
        followers_count: 0,
        following_count: following.len() as u64,
        posts,
        following,
        tags: vec!["x-archive".into()],
    })
}

fn strip_ytd_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(idx) = trimmed.find('[') {
        &trimmed[idx..]
    } else {
        trimmed
    }
}

fn parse_x_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    // Try RFC3339 first, then X's classic "Mon Dec 28 22:14:05 +0000 2026" format
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Utc));
    }
    DateTime::parse_from_str(raw, "%a %b %d %H:%M:%S %z %Y")
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn parse_num(v: Option<&Value>) -> u64 {
    match v {
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
        Some(Value::String(s)) => s.parse::<u64>().unwrap_or(0),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ytd_tweets_js_format() {
        let sample = r#"window.YTD.tweets.part0 = [
            {
                "tweet": {
                    "id_str": "1001",
                    "full_text": "Honestly I love building clean Rust systems late at night.",
                    "created_at": "Mon Dec 28 23:15:00 +0000 2026",
                    "favorite_count": "14",
                    "retweet_count": "2"
                }
            },
            {
                "tweet": {
                    "id_str": "1002",
                    "full_text": "RT @someone: Great essay on design.",
                    "created_at": "Tue Dec 29 00:05:00 +0000 2026",
                    "favorite_count": "0",
                    "retweet_count": "5"
                }
            }
        ]"#;

        let prof = parse_x_archive("@praise_dev", Some("Praise"), None, sample, None).unwrap();
        assert_eq!(prof.handle, "praise_dev");
        assert_eq!(prof.posts.len(), 2);
        assert!(!prof.posts[0].is_repost);
        assert!(prof.posts[1].is_repost);
    }
}
