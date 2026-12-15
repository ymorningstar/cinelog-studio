use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Film {
    pub id: String,
    pub title: String,
    pub year: i32,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<i64>,
    pub rating: Option<f64>,
    pub watched: bool,
    pub watched_date: Option<String>,
    pub director: Option<String>,
    pub country: Option<String>,
    pub genre: Option<String>,
    pub runtime: Option<i64>,
    pub synopsis: Option<String>,
    pub poster: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiaryEntry {
    pub film_id: String,
    pub date: String,
    pub rating: Option<f64>,
    pub rewatch: bool,
    pub review: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ImportResult {
    pub imported: usize,
    pub skipped: usize,
    pub diary_entries: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Stats {
    pub total: usize,
    pub watched: usize,
    pub rated: usize,
    pub average_rating: f64,
    pub decades: Vec<(String, usize)>,
    pub directors: Vec<(String, usize)>,
    pub countries: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Draft {
    pub style: String,
    pub body: String,
}
