use crate::db::Store;
use crate::models::{DiaryEntry, Film, ImportResult};
use rayon::prelude::*;
use std::{fs::File, io::Read, path::Path};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ImportError {
    #[error("zip: {0}")] Zip(#[from] zip::result::ZipError),
    #[error("io: {0}")] Io(#[from] std::io::Error),
    #[error("csv: {0}")] Csv(#[from] csv::Error),
    #[error("db: {0}")] Db(#[from] rusqlite::Error),
    #[error("missing watched.csv")] MissingWatched,
}

struct Parsed { films: Vec<Film>, diary: Vec<DiaryEntry> }

fn slug(name: &str, year: i32) -> String {
    let mut out = String::new();
    for ch in name.to_lowercase().chars() {
        if ch.is_alphanumeric() { out.push(ch); } else if !out.ends_with('-') { out.push('-'); }
    }
    format!("{}-{}", out.trim_matches('-'), year)
}

fn read_files(path: &Path) -> Result<Vec<(String, Vec<String>)>, ImportError> {
    let file = File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if !name.ends_with(".csv") { continue; }
        let mut text = String::new();
        entry.read_to_string(&mut text)?;
        files.push((name, text.lines().map(str::to_string).collect()));
    }
    Ok(files)
}

fn parse_file(name: &str, lines: &[String]) -> Parsed {
    let mut films = Vec::new();
    let mut diary = Vec::new();
    if lines.is_empty() { return Parsed { films, diary }; }
    let headers: Vec<&str> = lines[0].split(',').collect();
    let idx = |label: &str| headers.iter().position(|h| h.eq_ignore_ascii_case(label));
    let name_i = idx("Name").or_else(|| idx("title")).unwrap_or(1);
    let year_i = idx("Year").or_else(|| idx("year")).unwrap_or(2);
    let rating_i = idx("Rating");
    let date_i = idx("Date");
    let watched_i = idx("Watched Date");
    let rewatch_i = idx("Rewatch");
    let review_i = idx("Review");
    for line in &lines[1..] {
        let record = match csv::ReaderBuilder::new().has_headers(false).from_reader(line.as_bytes()).records().next() {
            Some(Ok(record)) => record, _ => continue,
        };
        let fields: Vec<&str> = record.iter().collect();
        if fields.len() <= year_i { continue; }
        let title = fields.get(name_i).unwrap_or(&"").trim().to_string();
        let year: i32 = fields.get(year_i).unwrap_or(&"0").trim().parse().unwrap_or(0);
        if title.is_empty() || year == 0 { continue; }
        let id = slug(&title, year);
        let rating = rating_i.and_then(|i| fields.get(i)).and_then(|v| v.trim().parse().ok());
        let metadata = name.contains("metadata");
        let get = |label: &str| idx(label).and_then(|i| fields.get(i)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let entry_date = date_i.and_then(|i| fields.get(i)).unwrap_or(&"").trim().to_string();
        let watched_date = watched_i.and_then(|i| fields.get(i).copied()).unwrap_or(entry_date.as_str()).trim().to_string();
        let rewatch = rewatch_i.and_then(|i| fields.get(i)).map(|v| v.trim() == "Yes").unwrap_or(false);
        let review = review_i.and_then(|i| fields.get(i)).filter(|v| !v.trim().is_empty()).map(|v| v.trim().to_string());
        let is_diary = name.contains("diary") || name.contains("reviews");
        if is_diary {
            diary.push(DiaryEntry { film_id: id.clone(), date: if entry_date.is_empty() { "unknown".into() } else { entry_date }, rating, rewatch, review });
        }
        films.push(Film { id, title, year, rating, watched: !metadata,
            watched_date: (!watched_date.is_empty()).then_some(watched_date),
            director: get("Director"), country: get("Country"), genre: get("Genre"),
            runtime: get("Runtime").and_then(|v| v.parse().ok()), imdb_id: get("imdb_id"),
            synopsis: get("Synopsis"), ..Default::default() });
    }
    Parsed { films, diary }
}

pub fn import_zip(store: &Store, path: impl AsRef<Path>) -> Result<ImportResult, ImportError> {
    let files = read_files(path.as_ref())?;
    if !files.iter().any(|(name, _)| name.ends_with("watched.csv")) { return Err(ImportError::MissingWatched); }
    let parsed: Vec<Parsed> = files.par_iter().map(|(name, lines)| parse_file(name, lines)).collect();
    let mut imported = 0; let mut skipped = 0; let mut diary_count = 0;
    for batch in parsed {
        for mut film in batch.films {
            // ratings.csv is authoritative for the numeric rating.
            if let Some(existing) = store.film(&film.id)? {
                film.rating = film.rating.or(existing.rating);
            }
            if store.upsert_film(&film)? { imported += 1 } else { skipped += 1 }
        }
        for entry in batch.diary { store.add_diary(&entry)?; diary_count += 1; }
    }
    let total = store.stats()?.total;
    Ok(ImportResult { imported, skipped, diary_entries: diary_count, total })
}
