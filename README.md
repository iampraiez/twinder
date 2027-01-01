# twinder

A privacy-first, **6-pillar social compatibility engine** for X/Twitter built in **Rust (Axum + SQLite + resvg)** and **pure HTML/CSS/SVG**.

Upload your X Archive (`tweets.js` + optional `following.js`) directly in your browser. **Your raw tweets never leave your device** — only a ~4 KB mathematical fingerprint (and SHA-256 hashed following IDs) syncs to the living match pool so your **Top 3 Matches** and **1v1 Point Grades** stay fresh as new people join.

---

## Features

- **100% Browser-Side Extraction (`web/extractor.js`):** Parses up to 1,200 newest posts locally in the browser and SHA-256 hashes followed account IDs via Web Crypto. Zero scraping, zero X login, zero external API keys.
- **6-Pillar Compatibility Engine (`src/engine/`):**
  1. **Linguistic Style Matching (LSM)** — Pennebaker & Ireland 9-category function-word synchrony + writing cadence.
  2. **Big Five (OCEAN) & Interpersonal Circumplex** — Warmth similarity, Carson Dominance complementarity, and asymmetric Neuroticism stability.
  3. **Schwartz Values & Moral Foundations** — 2D value circumplex angular similarity + Jensen-Shannon divergence over the 5 Moral Foundations.
  4. **Multi-Facet Interest Resonance** — Soft Optimal Transport (weighted bidirectional max-similarity) across clustered topic centroids.
  5. **24-Hour Circadian Rhythm** — Exact 1D Circular Earth Mover's Distance (Wasserstein-1) wrapping cleanly across midnight.
  6. **Social Graph Homophily** — Zero-knowledge Adamic-Adar & Jaccard overlap over SHA-256 hashed following graphs (with automatic weight renormalization when absent).
- **3 Dynamic Lenses:** Switch between **Romance**, **Friendship**, and **Intellectual** to shift pillar weights and circumplex scoring rules in real time.
- **Bayesian Confidence Calibration:** Conservatively scales sparse-history profiles toward the baseline so scores stay honest.
- **Shareable Portrait Cards & PNG Previews:** Responsive portrait `/card` posters + pure-Rust `resvg` `1200×630` PNG OpenGraph cards (`/og/match.png`).
- **Friend Challenge Loop:** Invite friends who haven't joined yet with a one-tap Challenge Link (`/?invite=@you&target=@friend`).

---

## Quick Start

### Prerequisites
- [Rust](https://rustup.rs/) (stable toolchain)

### Run Locally
```bash
cargo run
```
Open **http://127.0.0.1:3000**.

### Test on Other Devices on Your Wi-Fi / LAN
```bash
HOST=0.0.0.0 PORT=3000 cargo run
```
Then open `http://<YOUR_LOCAL_IP>:3000` on your phone or tablet.

### Run Tests
```bash
cargo test
```

### Deploy with Docker
```bash
docker build -t twinder .
docker run -p 3000:3000 -v twinder-data:/app/data twinder
```

Environment variables:
- `HOST` — bind address (default `127.0.0.1`, set to `0.0.0.0` in Docker/LAN)
- `PORT` — HTTP port (default `3000`)
- `TWINDER_DB_PATH` — SQLite file path (default `data/twinder.db`)

---

## Project Structure

```text
src/
├── main.rs              # Tokio runtime, SQLite boot, Axum server
├── domain/              # Strongly typed profiles, fingerprints & match reports
├── engine/              # 6-pillar math & psycholinguistic scoring modules + tests
├── providers/           # X archive parser & optional seeded sample personas
├── retrieval/           # Living fingerprint pool & Top-3 ranking
├── storage/             # Bundled SQLite persistence & opt-out store
└── api/                 # Axum REST routes, rate limiter, CSP & PNG OG card renderer
web/
├── index.html           # Join, Top 3 & 1v1 Grade single-viewport editorial UI
├── about.html           # Methodology & privacy documentation
├── card.html            # Responsive portrait shareable match card
├── extractor.js         # 100% client-side X Archive parser & SHA-256 graph hasher
├── api.js               # Thin HTTP client
├── app.js               # UI state, custom toggles, SVG diagrams & live pool polling
└── styles.css           # Warm editorial light-first design system
```

## License

[MIT](LICENSE)
