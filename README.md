<p align="center">
  <img src="./assets/readme/logo.svg" width="84" height="84" alt="twinder logo" />
</p>

<h2 align="center">Find the minds on your exact wavelength — without scraping a single tweet.</h2>

<p align="center">
  <a href="https://github.com/iampraiez/twinder/actions/workflows/ci.yml"><img src="https://github.com/iampraiez/twinder/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Rust-Axum%20%2B%20SQLite-b85d43?style=flat" alt="Rust" />
  <img src="https://img.shields.io/badge/Frontend-Vanilla%20JS%20%E2%80%A2%20Zero%20Build-465775?style=flat" alt="Vanilla JavaScript, zero build" />
  <img src="https://img.shields.io/badge/Privacy-Local%20Extraction-3b6a58?style=flat" alt="Privacy First" />
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-465775?style=flat" alt="MIT License" /></a>
</p>

<p align="center">
  <a href="#why-twinder">Why twinder</a> ·
  <a href="#the-6-pillars">The 6 Pillars</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#quick-start">Quick Start</a>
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

### Why these pillars still matter

The six pillars combine different, explainable signals rather than asking a black-box model to infer compatibility from private posts. Linguistic style, personality/circumplex, values, interests, circadian rhythm, and hashed social-graph overlap each contribute a visible score and insight. If English LSM or graph data is unavailable, its weight is redistributed across the available pillars; confidence is still shrunk toward the prior when either account has few authored posts. The Romance, Friendship, and Intellectual lenses change weights and selected personality rules, not the underlying scoring authority or report format.

### Optional richer local extraction

Lexicon extraction remains the default. The **Richer local features** checkbox adds a compact, fixed-dimensional hashed character n-gram signal to topic-cluster terms, computed only in the browser. It uses the same `ProfileFeatures` and `UserFingerprint` JSON fields; the option does not change fingerprint or `MatchReport` schemas. It is experimental and may modestly increase fingerprint size.

Following IDs are SHA-256 hashed in-browser with Web Crypto. The extractor does not substitute a weaker hash: where secure hashing is unavailable, it reports an error and asks you to omit `following.js` or use HTTPS. The graph pillar remains unavailable if no hashed follow list is supplied.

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

<p align="center">
  MIT License · Built by <a href="https://github.com/iampraiez">@iampraiez</a>
</p>
