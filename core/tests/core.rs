use cinelog_core::{Store, Vault, generate, import_zip, letterboxd_url};
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("cinelog-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

#[test]
fn imports_dedupes_and_enriches() {
    let store = Store::open(tmp("import.db")).unwrap();
    let first = import_zip(&store, "../tests-fixtures/letterboxd.zip").unwrap();
    assert_eq!(first.imported, 11);
    assert!(first.skipped >= 1);
    assert_eq!(first.total, 11);
    let stats = store.stats().unwrap();
    assert_eq!(stats.watched, 11);
    let film = store.film("cairo-station-1958").unwrap().unwrap();
    assert_eq!(film.director.as_deref(), Some("Youssef Chahine"));
    assert_eq!(film.imdb_id.as_deref(), Some("tt0051390"));
    let second = import_zip(&store, "../tests-fixtures/letterboxd.zip").unwrap();
    assert_eq!(second.imported, 0);
}

#[test]
fn filters_and_stats_are_real() {
    let store = Store::open(tmp("filter.db")).unwrap();
    import_zip(&store, "../tests-fixtures/letterboxd.zip").unwrap();
    let wong = store.films(Some("mood"), false, 10).unwrap();
    assert_eq!(wong.len(), 1);
    assert_eq!(wong[0].rating, Some(4.5));
    let stats = store.stats().unwrap();
    assert!(stats.average_rating > 3.5);
    assert!(stats.decades.iter().any(|(d, _)| d == "1950s"));
}

#[test]
fn drafts_cover_four_styles_and_languages() {
    let store = Store::open(tmp("draft.db")).unwrap();
    import_zip(&store, "../tests-fixtures/letterboxd.zip").unwrap();
    let film = store.film("cairo-station-1958").unwrap().unwrap();
    let en = generate(&film, 4.0, "en", false);
    assert_eq!(en.len(), 4);
    assert!(en[0].body.contains("Cairo Station"));
    let ar = generate(&film, 4.0, "ar", true);
    assert!(ar.iter().all(|d| d.body.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c))));
    assert_eq!(letterboxd_url("tt0051390"), "https://letterboxd.com/imdb/tt0051390/");
}

#[test]
fn vault_encrypts_and_rejects_wrong_passphrase() {
    let path = tmp("vault.json");
    let mut vault = Vault::open(&path, "correct horse").unwrap();
    vault.set("tmdb", "secret-token-123").unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(!raw.contains("secret-token-123"));
    let reopened = Vault::open(&path, "correct horse").unwrap();
    assert_eq!(reopened.get("tmdb"), Some("secret-token-123"));
    assert!(Vault::open(&path, "wrong pass").is_err());
    assert!(Vault::redact("secret-token-123").contains("..."));
}

#[test]
fn provider_catalog_and_offline_fallback() {
    let providers = cinelog_core::providers::catalog();
    assert!(providers.len() >= 63);
    assert!(providers.iter().any(|p| p.id == "anthropic"));
    assert!(!cinelog_core::providers::curated("openai").is_empty());
    let store = Store::open(tmp("providers.db")).unwrap();
    import_zip(&store, "../tests-fixtures/letterboxd.zip").unwrap();
    let film = store.film("cairo-station-1958").unwrap().unwrap();
    let drafts = cinelog_core::providers::offline_or_ai(&film, 4.0, "en", false, None, None, None);
    assert_eq!(drafts.len(), 4);
}
