//! Cloudflare Worker entry point. Scoring, parsing and card rendering are shared
//! with the native server; only HTTP routing and storage (D1) live here.
#![allow(dead_code)]

#[path = "../../src/domain/mod.rs"]
mod domain;
#[path = "../../src/engine/mod.rs"]
mod engine;
#[path = "../../src/og.rs"]
mod og;
#[path = "../../src/providers/mod.rs"]
mod providers;

mod store;

use serde::{Deserialize, Serialize};
use worker::*;

use domain::{
    CandidatePool, CompatibilityMode, MatchReport, Platform, ProfileSummary, TopMatchesResponse,
    UserFingerprint,
};
use engine::{compute_match_fingerprints, fingerprint_from_profile};
use og::{escape_html, render_og_card_svg};
use providers::{ProviderError, normalize_handle, x_archive::parse_x_archive};

const MAX_UPLOAD_BYTES: usize = 4 * 1024 * 1024;
const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; script-src 'self'; connect-src 'self'";

enum ApiError {
    Status(u16, &'static str, String),
    Internal(Error),
}

impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        ApiError::Internal(e)
    }
}

impl From<ProviderError> for ApiError {
    fn from(value: ProviderError) -> Self {
        match value {
            ProviderError::NotFound(h) => ApiError::Status(404, "not_joined", format!(
                "@{h} hasn't joined twinder yet — invite them to drop their X Archive or join the pool yourself."
            )),
            ProviderError::Parse(msg) => ApiError::Status(400, "bad_request", msg),
            ProviderError::Forbidden(h) => ApiError::Status(403, "forbidden", format!(
                "@{h} is already claimed. Use the browser where you joined (or supply your private edit key) to update or remove it."
            )),
        }
    }
}

type ApiResult = std::result::Result<Response, ApiError>;

fn bad(msg: &str) -> ApiError {
    ApiError::Status(400, "bad_request", msg.into())
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let response = match route(req, &env).await {
        Ok(r) => r,
        Err(ApiError::Status(status, code, message)) => {
            Response::from_json(&serde_json::json!({ "error": message, "code": code }))?
                .with_status(status)
        }
        Err(ApiError::Internal(e)) => {
            console_error!("request failed: {e}");
            Response::from_json(&serde_json::json!({
                "error": "Something went wrong — please try again.", "code": "internal"
            }))?
            .with_status(500)
        }
    };

    // Asset responses have immutable headers, so copy them before adding ours.
    let headers = Headers::new();
    for (k, v) in response.headers().entries() {
        headers.append(&k, &v)?;
    }
    headers.set("X-Content-Type-Options", "nosniff")?;
    headers.set("X-Frame-Options", "DENY")?;
    headers.set("Referrer-Policy", "strict-origin-when-cross-origin")?;
    headers.set("Content-Security-Policy", CSP)?;
    Ok(response.with_headers(headers))
}

async fn route(mut req: Request, env: &Env) -> ApiResult {
    let url = req.url()?;
    let path = url.path().to_string();
    let method = req.method();

    if path.starts_with("/api/") {
        let ip = req.headers().get("cf-connecting-ip")?.unwrap_or_else(|| "local".into());
        if !env.rate_limiter("LIMITER")?.limit(ip).await?.success {
            return Err(ApiError::Status(
                429,
                "rate_limited",
                "Too many requests — please wait a few seconds and try again.".into(),
            ));
        }
        let db = env.d1("DB")?;
        return match (method, path.as_str()) {
            (Method::Get, "/api/health") => {
                let (total, real) = store::count(&db).await?;
                Ok(Response::from_json(&serde_json::json!({
                    "status": "ok",
                    "engine": "twinder-local-fingerprint-v2",
                    "indexed_profiles": total,
                    "real_members": real,
                }))?)
            }
            (Method::Get, "/api/profiles") => {
                let mut list: Vec<ProfileSummary> =
                    store::all(&db).await?.iter().map(ProfileSummary::from).collect();
                list.sort_by(|a, b| {
                    let rank = |p: Platform| if p == Platform::XArchive { 0 } else { 1 };
                    rank(a.platform).cmp(&rank(b.platform)).then_with(|| a.handle.cmp(&b.handle))
                });
                Ok(Response::from_json(&list)?)
            }
            (Method::Delete, p) if p.starts_with("/api/profiles/") => {
                let handle = normalize_handle(&p["/api/profiles/".len()..]);
                let key = edit_key(&req)?;
                let removed = store::remove(&db, &handle, key.as_deref()).await?;
                Ok(Response::from_json(&serde_json::json!({
                    "handle": handle, "removed": removed, "opted_out": true
                }))?)
            }
            (Method::Post, "/api/sync-fingerprint") => {
                let key = edit_key(&req)?;
                let mut fp: UserFingerprint = body(&mut req).await?;
                fp.platform = Platform::XArchive;
                let (saved, issued) = store::upsert(&db, fp, key.as_deref()).await?;
                Ok(Response::from_json(&serde_json::json!({
                    "profile": ProfileSummary::from(&saved),
                    "original_posts": saved.features.original_post_count,
                    "total_posts": saved.post_count,
                    "following_hashed": saved.following.len(),
                    "edit_key": issued,
                }))?)
            }
            (Method::Post, "/api/match") => {
                let m: MatchReq = body(&mut req).await?;
                if m.handle_a.trim().is_empty() || m.handle_b.trim().is_empty() {
                    return Err(bad("Both handles are required to calculate a compatibility grade."));
                }
                Ok(Response::from_json(&match_pair(&db, &m.handle_a, &m.handle_b, m.mode).await?)?)
            }
            (Method::Post, "/api/top-matches") => {
                let t: TopReq = body(&mut req).await?;
                if t.handle.trim().is_empty() {
                    return Err(bad("Please enter a handle to find your Top 3 matches."));
                }
                Ok(Response::from_json(&top_matches(&db, t).await?)?)
            }
            (Method::Post, "/api/import-x-archive") => {
                let key = edit_key(&req)?;
                let a: ImportReq = body(&mut req).await?;
                let profile = parse_x_archive(
                    &a.handle,
                    a.display_name.as_deref(),
                    a.bio.as_deref(),
                    &a.tweets_js,
                    a.following_js.as_deref(),
                )?;
                let (saved, issued) =
                    store::upsert(&db, fingerprint_from_profile(&profile), key.as_deref()).await?;
                Ok(Response::from_json(&serde_json::json!({
                    "profile": ProfileSummary::from(&saved),
                    "original_posts": saved.features.original_post_count,
                    "total_posts": saved.post_count,
                    "edit_key": issued,
                }))?)
            }
            _ => Err(ApiError::Status(404, "not_found", "Not found".into())),
        };
    }

    match path.as_str() {
        "/og/match.svg" | "/og/match.png" => {
            let q: OgQuery = req.query().map_err(|_| bad("Both handles are required."))?;
            let db = env.d1("DB")?;
            let svg = render_og_card_svg(&match_pair(&db, &q.a, &q.b, q.mode).await?);
            if path.ends_with(".svg") {
                let h = Headers::new();
                h.set("Content-Type", "image/svg+xml; charset=utf-8")?;
                return Ok(Response::ok(svg)?.with_headers(h));
            }
            let h = Headers::new();
            h.set("Content-Type", "image/png")?;
            Ok(Response::from_bytes(render_png(&svg)?)?.with_headers(h))
        }
        "/" => index(req, env).await,
        _ => Ok(env.assets("ASSETS")?.fetch_request(req).await?),
    }
}

/// `/` with OpenGraph tags when a shared match link (`?a=..&b=..`) is opened.
async fn index(req: Request, env: &Env) -> ApiResult {
    let query: Option<OgQuery> = req.query().ok();
    // Social crawlers need an absolute image URL.
    let origin = req.url()?.origin().ascii_serialization();
    let mut page = env.assets("ASSETS")?.fetch_request(req).await?;
    let Some(q) = query else { return Ok(page) };
    let db = env.d1("DB")?;
    let Ok(report) = match_pair(&db, &q.a, &q.b, q.mode).await else {
        return Ok(page);
    };
    if page.status_code() != 200 {
        return Ok(page);
    }

    let title = format!(
        "@{} × @{} — {:.1} ({}) on twinder",
        escape_html(&report.user_a.handle),
        escape_html(&report.user_b.handle),
        report.overall_score,
        escape_html(&report.grade)
    );
    let desc = format!(
        "{} · {} — {}",
        escape_html(&report.archetype),
        escape_html(&report.tier_label),
        escape_html(&report.archetype_summary)
    );
    let mode = match q.mode {
        CompatibilityMode::Romance => "romance",
        CompatibilityMode::Friendship => "friendship",
        CompatibilityMode::Intellectual => "intellectual",
    };
    let img = format!(
        "{origin}/og/match.png?a={}&amp;b={}&amp;mode={mode}",
        escape_html(&report.user_a.handle),
        escape_html(&report.user_b.handle)
    );
    let meta = format!(
        r#"    <meta property="og:title" content="{title}" />
    <meta property="og:description" content="{desc}" />
    <meta property="og:image" content="{img}" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="{title}" />
    <meta name="twitter:description" content="{desc}" />
    <meta name="twitter:image" content="{img}" />
  </head>"#
    );
    let html = page.text().await?.replacen("  </head>", &meta, 1);
    Ok(Response::from_html(html)?)
}

fn render_png(svg: &str) -> Result<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    let mut opt = usvg::Options::default();
    let fonts = opt.fontdb_mut();
    fonts.load_font_data(include_bytes!("../fonts/DejaVuSerif.ttf").to_vec());
    fonts.load_font_data(include_bytes!("../fonts/DejaVuSans.ttf").to_vec());
    fonts.load_font_data(include_bytes!("../fonts/DejaVuSans-Bold.ttf").to_vec());
    fonts.load_font_data(include_bytes!("../fonts/DejaVuSansMono.ttf").to_vec());
    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| Error::RustError(e.to_string()))?;
    let mut pixmap = tiny_skia::Pixmap::new(1200, 630)
        .ok_or_else(|| Error::RustError("pixmap allocation failed".into()))?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|e| Error::RustError(e.to_string()))
}

fn edit_key(req: &Request) -> Result<Option<String>> {
    Ok(req
        .headers()
        .get("x-edit-key")?
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty()))
}

async fn body<T: for<'de> Deserialize<'de>>(req: &mut Request) -> std::result::Result<T, ApiError> {
    let too_big = || ApiError::Status(413, "too_large", "Upload is too large.".into());
    let declared = req.headers().get("content-length")?.and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > MAX_UPLOAD_BYTES) {
        return Err(too_big());
    }
    let bytes = req.bytes().await?;
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(too_big());
    }
    serde_json::from_slice(&bytes).map_err(|_| bad("Invalid request body."))
}

#[derive(Deserialize)]
struct MatchReq {
    handle_a: String,
    handle_b: String,
    #[serde(default)]
    mode: CompatibilityMode,
}

#[derive(Deserialize)]
struct TopReq {
    handle: String,
    #[serde(default)]
    mode: CompatibilityMode,
    #[serde(default)]
    pool: CandidatePool,
}

#[derive(Deserialize)]
struct ImportReq {
    handle: String,
    display_name: Option<String>,
    bio: Option<String>,
    tweets_js: String,
    following_js: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct OgQuery {
    a: String,
    b: String,
    #[serde(default)]
    mode: CompatibilityMode,
}

async fn match_pair(
    db: &D1Database,
    a: &str,
    b: &str,
    mode: CompatibilityMode,
) -> std::result::Result<MatchReport, ApiError> {
    let a = store::get(db, a).await?;
    let b = store::get(db, b).await?;
    Ok(compute_match_fingerprints(&a, &b, mode))
}

async fn top_matches(
    db: &D1Database,
    t: TopReq,
) -> std::result::Result<TopMatchesResponse, ApiError> {
    let subject = store::get(db, &t.handle).await?;
    let candidates: Vec<UserFingerprint> = store::all(db)
        .await?
        .into_iter()
        .filter(|c| c.handle.to_lowercase() != subject.handle.to_lowercase())
        .filter(|c| t.pool != CandidatePool::MyCircle || c.platform == Platform::XArchive)
        .collect();
    let mut reports: Vec<MatchReport> = candidates
        .iter()
        .map(|c| compute_match_fingerprints(&subject, c, t.mode))
        .collect();
    reports.sort_by(|a, b| b.overall_score.total_cmp(&a.overall_score));
    reports.truncate(3);
    Ok(TopMatchesResponse {
        mode: t.mode,
        pool: t.pool,
        subject: ProfileSummary::from(&subject),
        candidates_evaluated: candidates.len(),
        top_matches: reports,
    })
}
