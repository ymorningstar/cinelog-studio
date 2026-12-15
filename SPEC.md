# cinelog-studio — Engineering Specification

Status: working core, v0.1.0.

## Import
Official Letterboxd ZIP: `watched.csv`, `ratings.csv`, `diary.csv`, `reviews.csv` plus optional `metadata.csv`. CSV rows are parsed in parallel with rayon. Film id is a slug of title+year. Upsert merges rating/metadata with COALESCE. Duplicate rows count as skipped; re-import is idempotent. Missing watched.csv is an error.

## Storage
SQLite WAL with `films`, `diary`, `drafts`; indexes on year/title. Film includes imdb/tmdb ids, rating, watched, director, country, genre, runtime, synopsis, poster. Stats group decade, director, country. List supports search, watched-only, limit 4000.

## Drafts
Four styles (witty, critic, poetic, oneliner) parameterized by stars, language (en/ar), spoiler. Deterministic string templates grounded in title/year/genre/director; spoiler adds one generic wrapped-language sentence. Saved to drafts table.

## Vault
Argon2id → 32-byte key; AES-256-GCM with random nonce; JSON blob with base64 salt/nonce/ciphertext. Wrong passphrase fails at decrypt. Keys never plaintext on disk; redaction exposes first 3/last 2.

## Tauri
Commands: import_letterboxd, films, stats, drafts, open_letterboxd. State holds Mutex<Store>. `open_letterboxd` builds a native WebviewWindow with `letterboxd.com/imdb/{id}/` at 760×900, x=700. No automated posting, no credential handling.

## UI
React 19 + Vite. HTTP adapter for browser, Tauri invoke in desktop. Five data-theme palettes; Web Audio AmbientMixer with five procedural channels and master mute; keyboard S/N/M/1–4. Drafts EN/AR and spoiler toggle. Letterboxd opens in new tab or native window.

## Tests
Rust: import counts/dedupe/enrichment, filters/stats, drafts EN/AR, vault round-trip/wrong pass. TS: channel labels; build. Tauri `cargo check` verified on Windows. CI: core tests + UI install/build/test.

## Limits
Second window rather than embedded multi-webview; demo metadata not live TMDB; no automated posting; templates not LLM; fixture 11 films; no mobile.
