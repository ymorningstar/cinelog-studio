use serde_json::Value;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TmdbError { #[error("http: {0}")] Http(String), #[error("invalid payload")] Invalid }

#[derive(Default)]
pub struct TmdbCache { cache: HashMap<String, Value> }

impl TmdbCache {
    pub fn new() -> Self { Self::default() }
    pub fn search_and_external(&mut self, token: &str, title: &str, year: i32) -> Result<(i64, Option<String>), TmdbError> {
        let key = format!("{}:{}", title, year);
        if let Some(value) = self.cache.get(&key) {
            return Ok((value["id"].as_i64().unwrap_or(0), value["imdb_id"].as_str().map(str::to_string)));
        }
        let response = ureq::get("https://api.themoviedb.org/3/search/movie")
            .query("query", title).query("year", &year.to_string())
            .set("Authorization", &format!("Bearer {token}"))
            .call().map_err(|e| TmdbError::Http(e.to_string()))?;
        let body: Value = response.into_json().map_err(|_| TmdbError::Invalid)?;
        let id = body["results"][0]["id"].as_i64().ok_or(TmdbError::Invalid)?;
        let external = ureq::get(&format!("https://api.themoviedb.org/3/movie/{id}/external_ids"))
            .set("Authorization", &format!("Bearer {token}"))
            .call().map_err(|e| TmdbError::Http(e.to_string()))?;
        let ext: Value = external.into_json().map_err(|_| TmdbError::Invalid)?;
        let merged = serde_json::json!({"id": id, "imdb_id": ext["imdb_id"]});
        self.cache.insert(key, merged.clone());
        Ok((id, merged["imdb_id"].as_str().map(str::to_string)))
    }

    pub fn merge_fixture(&mut self, title: &str, year: i32, payload: Value) -> (i64, Option<String>) {
        let id = payload["id"].as_i64().unwrap_or(0);
        let imdb = payload["imdb_id"].as_str().map(str::to_string);
        self.cache.insert(format!("{}:{}", title, year), payload);
        (id, imdb)
    }
}

pub fn letterboxd_url(imdb_id: &str) -> String { format!("https://letterboxd.com/imdb/{imdb_id}/") }
