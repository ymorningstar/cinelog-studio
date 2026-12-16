# cinelog-studio

**Your Letterboxd backlog, with a memory and a split-screen checkout.** A Tauri v2 desktop studio that imports the official Letterboxd export ZIP into local SQLite, filters 4,000+ films, generates four cited draft cards, and opens Letterboxd beside the app for the human to finish the post.

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
[![CI](https://github.com/ymorningstar/cinelog-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/ymorningstar/cinelog-studio/actions/workflows/ci.yml)
![Rust 1.100](https://img.shields.io/badge/rust-1.100-000000.svg)
![Tauri v2](https://img.shields.io/badge/shell-Tauri%20v2-24C8D8.svg)
![React 19](https://img.shields.io/badge/ui-React%2019-61DAFB.svg)
![SQLite](https://img.shields.io/badge/store-SQLite%20WAL-003B57.svg)
![Human checkout](https://img.shields.io/badge/posting-human%20only-success.svg)
![RTL](https://img.shields.io/badge/drafts-EN%20%2F%20AR-brightgreen.svg)

![Live Demo](docs/demo.gif)

*Real capture against the real Rust core: import 11 films from the Letterboxd fixture, select Cairo Station, switch EN/AR drafts, toggle spoilers, and move through all five cinema themes. The UI adapter uses the same core over HTTP for browser capture; the Tauri app calls it through commands.*

---

## What is real

- **Rust core** (`cinelog-core`): rusqlite WAL database, parallel ZIP/CSV import with rayon, dedupe, metadata enrichment, decade/director/country stats, four deterministic draft styles, encrypted BYOK vault.
- **Tauri v2 shell**: commands for import/films/stats/drafts and `open_letterboxd`, which opens a **native second WebviewWindow** at `https://letterboxd.com/imdb/{imdb_id}/` beside the main window. No iframe, no `X-Frame-Options` problem, no automated posting.
- **Human checkout**: the operator signs in, handles any verification personally, chooses stars, edits a draft, and submits. The app never submits a review.
- **Five themes**: Cinema Velvet, Warm Criterion Sepia, Letterboxd Charcoal-Emerald, Midnight Nord Slate, Late-Night Amber.
- **Procedural Web Audio mixer**: projector hum, rain, vinyl crackle, café, brown/pink noise. Generated buffers/oscillators; zero audio downloads.
- **Keyboard-first**: `S`/`N` next, `1–4` copy draft, `M` mute ambient.

```mermaid
flowchart LR
    zip["Letterboxd export ZIP<br/>watched · ratings · diary · reviews"] --> rayon["rayon CSV parse"]
    rayon --> sqlite[("SQLite WAL<br/>films · diary · drafts")]
    sqlite --> stats["decades · directors · countries"]
    sqlite --> drafts["4 deterministic drafts<br/>EN / AR · spoiler toggle"]
    drafts --> ui["React 19 workspace"]
    stats --> ui
    ui --> tauri["Tauri v2 commands"]
    tauri --> window["native Letterboxd WebviewWindow"]
    window --> human["human signs in, stars, edits, submits"]
    vault["AES-256-GCM vault"] --> tmdb["TMDB token"]
```

## Windows download

**[Download the CineLog Studio v0.2.1 installer](https://github.com/ymorningstar/cinelog-studio/releases/latest)** — `.msi` and `_x64-setup.exe` built by Tauri v2 on Windows. Double-click, install, and run the desktop studio with no terminal.

## Quickstart

Prerequisites: Rust 1.100+, Node 22+, and the platform Tauri v2 requirements (WebView2 on Windows).

```bash
git clone https://github.com/ymorningstar/cinelog-studio.git
cd cinelog-studio
cd ui && npm ci && npm run build && cd ..
cd src-tauri && cargo tauri dev
```

The app expects a Letterboxd export ZIP path via the import command. The included fixture is `tests-fixtures/letterboxd.zip` (11 films, one duplicate, ratings, diary, reviews, metadata). `CINELOG_DB` selects the SQLite path; `TMDB_TOKEN` is read by the TMDB client and is never stored in SQLite.

### Browser demo core

For UI development and the recorded GIF, the same data layer is exposed by a small Rust HTTP binary:

```bash
cargo run -p cinelog-core --bin cinelog-dev
# http://127.0.0.1:4180 , serving ui/dist + /api/films /stats /drafts
```

The UI automatically uses Tauri `invoke` inside the desktop shell and `/api/*` in a browser. No mock data layer: both run the same `cinelog-core`.

### Split-screen checkout

Selecting a film reveals **Open Letterboxd beside studio**. In Tauri this builds a second native WebviewWindow (760×900 at x=700), so the sign-in page loads normally. In a browser it opens a tab. The app does not fill the review box, select stars, or submit.

## BYOK AI drafts

CineLog now ships a 65-provider catalog with live model discovery (OpenAI-compatible `/models`, Anthropic, Ollama tags) and ordered fallbacks. Open **AI provider** in the film panel, paste a key, discover models, and the four drafts come from the selected model; without a key, the deterministic four-template drafts remain. Keys are held in memory for the app session and are never written to SQLite or logs. A future release will route them through the encrypted vault.

## Tests

```bash
cargo test -p cinelog-core   # 4 Rust tests
cd ui && npx vitest run      # 1 audio-channel unit test
cd ui && npm run build       # TypeScript + Vite build
```

Rust tests cover ZIP import (11 unique from 12 watched rows), dedupe on re-import, metadata enrichment, search/stats, four EN/AR draft styles, vault encryption and wrong-passphrase rejection. The UI build and Tauri `cargo check` compile against the shared core. CI runs core tests + UI build/tests; Tauri packaging is not run in CI.

## Limitations, honestly

- **The split screen is a native second window, not two webviews embedded in one window.** It preserves the core requirement (no iframe, native WebView, human checkout) but is not a custom docked multi-webview layout.
- **No TMDB live key in the demo.** The client and cache exist with fixture-merge support; public demo films come from the exported metadata CSV. Live TMDB requests require `TMDB_TOKEN`.
- **No automated posting.** Stars, verification, and submission stay with the human.
- **The Letterboxd URL is opened for the human.** There is no scraping of the signed-in page and no CAPTCHA or 2FA handling.
- **The 4,000+ backlog is a UI/filter target.** The fixture has 11 films; the Rust list limit is 4,000 and SQLite handles more, but no large real export is bundled.
- **Ambient audio is procedural and synthesized**, so its character depends on the browser's Web Audio implementation; it is not a recording.
- **Drafts are deterministic templates**, not AI. The encrypted BYOK vault and provider-ready design are present, but the live LLM draft path is not wired in this core.
- **No mobile build.** Tauri desktop only.

## License

MIT © 2026 Youssif Abdelfattah.
