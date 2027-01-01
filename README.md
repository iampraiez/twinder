<p align="center">
  <img src="./assets/readme/logo.svg" width="84" height="84" alt="twinder logo" />
</p>

<h2 align="center">Find the minds on your exact wavelength — without scraping a single tweet.</h2>

<p align="center">
  <a href="https://github.com/iampraiez/twinder/actions/workflows/ci.yml"><img src="https://github.com/iampraiez/twinder/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Rust-Axum%20%2B%20SQLite-b85d43?style=flat" alt="Rust" />
  <img src="https://img.shields.io/badge/Privacy-Local%20Extraction-3b6a58?style=flat" alt="Privacy First" />
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-465775?style=flat" alt="MIT License" /></a>
</p>

<p align="center">
  <a href="#why-twinder">Why twinder</a> ·
  <a href="#the-6-pillars">The 6 Pillars</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#self-hosting">Self-Hosting</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/cover-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/cover-light.svg" />
    <img src="./assets/readme/cover-light.svg" alt="twinder compatibility cockpit" width="100%" />
  </picture>
</p>

<br />

## Why twinder

Most social compatibility tools ask a generic LLM to guess a percentage from two bios — or break every week fighting scrapers and paywalls.

**twinder** flips the model: drop your X Archive folder (`tweets.js` + optional `following.js`) directly in your browser. **Your raw tweets never leave your device.** Everything is distilled locally into a **~4 KB mathematical fingerprint** (with SHA-256 hashed following IDs) and compared continuously against a living Rust + SQLite pool — so your **Top 3 Matches** and **1v1 Point Grades** stay sharp as new people join.

<br />

## Everything in the box

<table align="center" width="100%">
  <tr>
    <td width="50%" valign="top">
      <h3>Zero-Scraping Privacy</h3>
      <p>
        1-click folder picker reads up to 1,200 newest posts inside your browser via <code>web/extractor.js</code>.
        Raw text stays local; followed account IDs are SHA-256 hashed via Web Crypto before syncing.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>3 Dynamic Lenses</h3>
      <p>
        Switch live between <strong>Romance</strong>, <strong>Friendship</strong>, and
        <strong>Intellectual</strong>. Each lens shifts the 6-pillar weight matrix and adjusts
        Interpersonal Circumplex &amp; Openness scoring rules.
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Living Match Pool &amp; Challenge Loop</h3>
      <p>
        Matches auto-refresh as new people join. Want a 1v1 grade with someone not in the pool yet?
        Send a 1-tap <strong>Challenge Link</strong> (<code>/?invite=@you</code>) to unlock your grade together.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>Portrait Cards &amp; Pure-Rust PNG Previews</h3>
      <p>
        Every match generates a responsive mobile portrait poster (<code>/card</code>) and a crisp
        <code>1200×630</code> PNG OpenGraph card rendered directly in Rust via <code>resvg</code>.
      </p>
    </td>
  </tr>
</table>

<br />

## The 6 Pillars

Before scoring, original authored posts and replies are separated from reposts so retweets never pollute your linguistic voice.

| # | Pillar | Grounded Theory & Math |
| :-: | :--- | :--- |
| **01** | **Linguistic Style (LSM)** | Pennebaker & Ireland 9-category function-word synchrony + writing cadence (auto-redistributes for non-English text) |
| **02** | **Personality & Circumplex** | Big Five (OCEAN) + Carson Interpersonal Circumplex: *Warmth* matches on similarity, *Dominance* balances on complementarity ($D_a + D_b \approx 1$), *Neuroticism* applies an asymmetric stability penalty |
| **03** | **Values & Worldview** | Schwartz 2D Value Circumplex angular similarity + Jensen-Shannon distance across the 5 Moral Foundations |
| **04** | **Interest Resonance** | Multi-facet topic clustering + Soft Optimal Transport (weighted bidirectional max-similarity) |
| **05** | **Circadian Rhythm** | Exact 1D Circular Earth Mover's Distance (Wasserstein-1 on a 24h UTC clock — 23:00 and 00:00 are 1h apart) |
| **06** | **Social Graph Homophily** | Zero-knowledge Adamic-Adar & Jaccard overlap over SHA-256 hashed following IDs (renormalizes cleanly if omitted) |

All composite scores pass through **Bayesian confidence shrinkage** ($\alpha = n_{\min} / (n_{\min} + 12)$) so sparse accounts never produce fake 99% readings.

<br />

## How It Works

```mermaid
flowchart LR
    A["X Archive Folder<br/>(tweets.js + following.js)"] --> B["Browser Extractor<br/>(6-Pillar Features + SHA-256)"]
    B -->|"~4 KB JSON Fingerprint<br/>(Zero Raw Tweets)"| C["Rust Axum API<br/>+ Rate Limiter"]
    C --> D["Bundled SQLite<br/>(Living Pool)"]
    D --> E["Top 3 · 1v1 Grade<br/>Portrait Card · PNG OG"]
```

<br />

## Quick Start

### Run locally (requires [Rust](https://rustup.rs/))

```bash
git clone https://github.com/iampraiez/twinder.git
cd twinder
cargo run
```

Open **http://127.0.0.1:3000**.

### Test across devices on your Wi-Fi / LAN

```bash
HOST=0.0.0.0 PORT=3000 cargo run
```

Open `http://<YOUR_LOCAL_IP>:3000` on your phone or tablet.

### Run the Rust unit test suite

```bash
cargo test
```

<br />

## Self-Hosting

```bash
docker build -t twinder .
docker run -p 3000:3000 -v twinder-data:/app/data twinder
```

<details>
<summary><strong>Environment variables &amp; project structure</strong></summary>

#### Environment Variables

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `HOST` | `127.0.0.1` | Bind address (`0.0.0.0` in Docker / LAN) |
| `PORT` | `3000` | HTTP listen port |
| `TWINDER_DB_PATH` | `data/twinder.db` | Bundled SQLite database path |

#### Repository Layout

```text
src/
├── main.rs          # Tokio runtime, SQLite boot, Axum server
├── domain/          # Profiles, fingerprints & match report types
├── engine/          # 6-pillar math & psycholinguistic modules + tests
├── providers/       # Archive parser & optional sample personas
├── retrieval/       # Living fingerprint pool & Top-3 ranking
├── storage/         # Bundled SQLite persistence & opt-out store
└── api/             # REST routes, rate limiter, CSP & resvg PNG renderer
web/
├── index.html       # Join, Top 3 & 1v1 Grade editorial cockpit
├── about.html       # Methodology & privacy documentation
├── card.html        # Responsive portrait shareable match poster
├── extractor.js     # 100% browser-side archive parser & SHA-256 hasher
├── api.js           # Thin HTTP client
├── app.js           # Custom toggles, SVG visuals & live pool polling
└── styles.css       # Warm light-first editorial design system
```

</details>

<br />

## Stack

- **Rust** (`axum`, `tokio`, `rusqlite` bundled, `resvg`, `chrono`, `serde`)
- **Vanilla HTML / CSS / ES Modules + pure SVG** (zero frontend build step, zero frameworks)

---

<p align="center">
  MIT License · Built by <a href="https://github.com/iampraiez">@iampraiez</a>
</p>

---

## Deploy to Cloudflare (Workers + D1)

The Worker in `worker/` serves `web/` and the API, reusing the Rust scoring code in `src/`.

```bash
cd worker
npx wrangler login
npx wrangler deploy
```

For a new Cloudflare account, first run `npx wrangler d1 create twinder`, put its ID in `wrangler.jsonc`, then run `npx wrangler d1 migrations apply twinder --remote`.

To deploy from GitHub with Workers Builds, set the root directory to `worker` and the deploy command to `npx wrangler deploy`.

Local development: `npx wrangler d1 migrations apply twinder --local && npx wrangler dev`.
