use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tower_http::services::{ServeDir, ServeFile};

use crate::domain::{
    CandidatePool, CompatibilityMode, MatchReport, Platform, ProfileSummary, UserFingerprint,
};
use crate::engine::fingerprint_from_profile;
use crate::og::{escape_html, render_og_card_svg};
use crate::providers::x_archive::parse_x_archive;
use crate::providers::ProviderError;
use crate::retrieval::ProfileStore;

const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);
const RATE_LIMIT_MAX_REQUESTS: usize = 90;
const MAX_UPLOAD_BYTES: usize = 4 * 1024 * 1024; // 4 MB safety cap (fingerprints are ~4 KB!)

#[derive(Clone, Default)]
struct RateLimiter {
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl RateLimiter {
    fn allow(&self, ip: &str) -> bool {
        let now = Instant::now();
        let Ok(mut map) = self.buckets.lock() else {
            return true;
        };
        let queue = map.entry(ip.to_string()).or_default();
        while let Some(&front) = queue.front() {
            if now.duration_since(front) > RATE_LIMIT_WINDOW {
                queue.pop_front();
            } else {
                break;
            }
        }
        if queue.len() >= RATE_LIMIT_MAX_REQUESTS {
            false
        } else {
            queue.push_back(now);
            true
        }
    }
}

pub fn build_router(store: ProfileStore) -> Router {
    let limiter = RateLimiter::default();

    let api = Router::new()
        .route("/health", get(health))
        .route("/profiles", get(list_profiles))
        .route("/profiles/{handle}", delete(delete_profile))
        .route("/sync-fingerprint", post(sync_fingerprint))
        .route("/match", post(match_pair))
        .route("/top-matches", post(top_matches))
        .route("/import-x-archive", post(import_x_archive))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .layer(middleware::from_fn_with_state(limiter, rate_limit_middleware))
        .with_state(store.clone());

    Router::new()
        .route("/", get(serve_index_with_og))
        .route("/og/match.svg", get(serve_og_match_svg))
        .route("/og/match.png", get(serve_og_match_png))
        .route_service("/card", ServeFile::new("web/card.html"))
        .route_service("/about", ServeFile::new("web/about.html"))
        .nest("/api", api)
        .fallback_service(ServeDir::new("web"))
        .with_state(store)
        .layer(middleware::from_fn(security_headers))
}

async fn rate_limit_middleware(
    State(limiter): State<RateLimiter>,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("local")
        .trim()
        .to_string();

    if !limiter.allow(&ip) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "error": "Too many requests — please wait a few seconds and try again."
            })),
        )
            .into_response();
    }
    next.run(req).await
}

async fn security_headers(req: axum::extract::Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; script-src 'self'; connect-src 'self'",
        ),
    );
    res
}

#[derive(Deserialize)]
struct IndexQuery {
    a: Option<String>,
    b: Option<String>,
    mode: Option<CompatibilityMode>,
}

async fn serve_index_with_og(
    State(store): State<ProfileStore>,
    Query(q): Query<IndexQuery>,
) -> impl IntoResponse {
    let mut html = std::fs::read_to_string("web/index.html")
        .unwrap_or_else(|_| "<!doctype html><html><body>twinder</body></html>".to_string());

    if let (Some(a), Some(b)) = (q.a, q.b) {
        let mode = q.mode.unwrap_or_default();
        if let Ok(report) = store.match_pair(&a, &b, mode).await {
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
            let mode_str = match mode {
                CompatibilityMode::Romance => "romance",
                CompatibilityMode::Friendship => "friendship",
                CompatibilityMode::Intellectual => "intellectual",
            };
            let og_img = format!(
                "/og/match.png?a={}&b={}&mode={}",
                escape_html(&report.user_a.handle),
                escape_html(&report.user_b.handle),
                mode_str
            );
            let meta_tags = format!(
                r#"    <meta property="og:title" content="{title}" />
    <meta property="og:description" content="{desc}" />
    <meta property="og:image" content="{og_img}" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="{title}" />
    <meta name="twitter:description" content="{desc}" />
    <meta name="twitter:image" content="{og_img}" />
  </head>"#
            );
            html = html.replacen("  </head>", &meta_tags, 1);
        }
    }

    Html(html)
}

#[derive(Deserialize)]
struct OgMatchQuery {
    a: String,
    b: String,
    #[serde(default)]
    mode: CompatibilityMode,
}

async fn serve_og_match_svg(
    State(store): State<ProfileStore>,
    Query(q): Query<OgMatchQuery>,
) -> Result<Response, ApiError> {
    let report = store.match_pair(&q.a, &q.b, q.mode).await?;
    let svg = render_og_card_svg(&report);
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        svg,
    )
        .into_response())
}

async fn serve_og_match_png(
    State(store): State<ProfileStore>,
    Query(q): Query<OgMatchQuery>,
) -> Result<Response, ApiError> {
    let report = store.match_pair(&q.a, &q.b, q.mode).await?;
    let svg = render_og_card_svg(&report);
    let png = render_svg_to_png(&svg).map_err(ApiError::Upstream)?;
    Ok((StatusCode::OK, [(header::CONTENT_TYPE, "image/png")], png).into_response())
}

fn render_svg_to_png(svg: &str) -> Result<Vec<u8>, String> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(1200, 630)
        .ok_or_else(|| "failed to allocate 1200x630 pixmap".to_string())?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct HealthResp {
    status: &'static str,
    engine: &'static str,
    indexed_profiles: usize,
    real_members: usize,
}

async fn health(State(store): State<ProfileStore>) -> Json<HealthResp> {
    let (total, real) = store.count().await;
    Json(HealthResp {
        status: "ok",
        engine: "twinder-local-fingerprint-v2",
        indexed_profiles: total,
        real_members: real,
    })
}

async fn list_profiles(State(store): State<ProfileStore>) -> Json<Vec<ProfileSummary>> {
    Json(store.list_summaries().await)
}

fn extract_edit_key(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-edit-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
}

async fn delete_profile(
    State(store): State<ProfileStore>,
    headers: HeaderMap,
    Path(handle): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let removed = store
        .remove_and_opt_out(&handle, extract_edit_key(&headers))
        .await?;
    Ok(Json(serde_json::json!({
        "handle": handle.trim_start_matches('@').to_lowercase(),
        "removed": removed,
        "opted_out": true
    })))
}

/// Primary privacy-first endpoint: receives ONLY the ~4 KB mathematical fingerprint extracted in the browser.
/// Issues a private `edit_key` on first join; subsequent updates require `X-Edit-Key`.
async fn sync_fingerprint(
    State(store): State<ProfileStore>,
    headers: HeaderMap,
    Json(mut fp): Json<UserFingerprint>,
) -> Result<impl IntoResponse, ApiError> {
    if fp.handle.trim().is_empty() {
        return Err(ApiError::BadRequest("Handle cannot be empty.".into()));
    }
    fp.platform = Platform::XArchive;
    let (saved, issued_key) = store
        .upsert_fingerprint(fp, extract_edit_key(&headers))
        .await?;
    Ok(Json(serde_json::json!({
        "profile": ProfileSummary::from(&saved),
        "original_posts": saved.features.original_post_count,
        "total_posts": saved.post_count,
        "following_hashed": saved.following.len(),
        "edit_key": issued_key,
    })))
}

#[derive(Deserialize)]
struct MatchReq {
    handle_a: String,
    handle_b: String,
    #[serde(default)]
    mode: CompatibilityMode,
}

async fn match_pair(
    State(store): State<ProfileStore>,
    Json(req): Json<MatchReq>,
) -> Result<impl IntoResponse, ApiError> {
    if req.handle_a.trim().is_empty() || req.handle_b.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "Both handles are required to calculate a compatibility grade.".into(),
        ));
    }
    let report = store
        .match_pair(&req.handle_a, &req.handle_b, req.mode)
        .await?;
    Ok(Json(report))
}

#[derive(Deserialize)]
struct TopMatchesReq {
    handle: String,
    #[serde(default)]
    mode: CompatibilityMode,
    #[serde(default)]
    pool: CandidatePool,
}

async fn top_matches(
    State(store): State<ProfileStore>,
    Json(req): Json<TopMatchesReq>,
) -> Result<impl IntoResponse, ApiError> {
    if req.handle.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "Please enter a handle to find your Top 3 matches.".into(),
        ));
    }
    let resp = store
        .find_top_matches(&req.handle, req.mode, req.pool)
        .await?;
    Ok(Json(resp))
}

#[derive(Deserialize)]
struct ImportArchiveReq {
    handle: String,
    display_name: Option<String>,
    bio: Option<String>,
    tweets_js: String,
    following_js: Option<String>,
}

/// Optional server-side archive fallback (primary flow runs 100% in browser via /api/sync-fingerprint).
async fn import_x_archive(
    State(store): State<ProfileStore>,
    headers: HeaderMap,
    Json(req): Json<ImportArchiveReq>,
) -> Result<impl IntoResponse, ApiError> {
    let profile = parse_x_archive(
        &req.handle,
        req.display_name.as_deref(),
        req.bio.as_deref(),
        &req.tweets_js,
        req.following_js.as_deref(),
    )?;
    let fp = fingerprint_from_profile(&profile);
    let (saved, issued_key) = store
        .upsert_fingerprint(fp, extract_edit_key(&headers))
        .await?;
    Ok(Json(serde_json::json!({
        "profile": ProfileSummary::from(&saved),
        "original_posts": saved.features.original_post_count,
        "total_posts": saved.post_count,
        "edit_key": issued_key,
    })))
}

#[derive(Debug)]
enum ApiError {
    BadRequest(String),
    NotFound(String),
    Forbidden(String),
    Upstream(String),
}

impl From<ProviderError> for ApiError {
    fn from(value: ProviderError) -> Self {
        match value {
            ProviderError::NotFound(h) => ApiError::NotFound(format!(
                "@{h} hasn't joined twinder yet — invite them to drop their X Archive or join the pool yourself."
            )),
            ProviderError::Parse(msg) => ApiError::BadRequest(msg),
            ProviderError::Forbidden(h) => ApiError::Forbidden(format!(
                "@{h} is already claimed. Use the browser where you joined (or supply your private edit key) to update or remove it."
            )),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, "bad_request", m),
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, "not_joined", m),
            ApiError::Forbidden(m) => (StatusCode::FORBIDDEN, "forbidden", m),
            ApiError::Upstream(m) => (StatusCode::BAD_GATEWAY, "upstream", m),
        };
        (status, Json(serde_json::json!({ "error": message, "code": code }))).into_response()
    }
}
