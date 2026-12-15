use crate::models::{DiaryEntry, Film, ImportResult, Stats};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct Store { conn: Connection }

impl Store {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS films(
                id TEXT PRIMARY KEY, title TEXT NOT NULL, year INTEGER NOT NULL,
                imdb_id TEXT, tmdb_id INTEGER, rating REAL, watched INTEGER NOT NULL DEFAULT 1,
                watched_date TEXT, director TEXT, country TEXT, genre TEXT, runtime INTEGER,
                synopsis TEXT, poster TEXT);
            CREATE TABLE IF NOT EXISTS diary(
                id INTEGER PRIMARY KEY AUTOINCREMENT, film_id TEXT NOT NULL REFERENCES films(id),
                date TEXT NOT NULL, rating REAL, rewatch INTEGER NOT NULL DEFAULT 0, review TEXT);
            CREATE TABLE IF NOT EXISTS drafts(
                id INTEGER PRIMARY KEY AUTOINCREMENT, film_id TEXT NOT NULL, style TEXT NOT NULL,
                body TEXT NOT NULL, stars REAL, language TEXT, spoiler INTEGER, created TEXT DEFAULT CURRENT_TIMESTAMP);
            CREATE INDEX IF NOT EXISTS films_year ON films(year);
            CREATE INDEX IF NOT EXISTS films_title ON films(title COLLATE NOCASE);
        ")?;
        Ok(Self { conn })
    }

    pub fn upsert_film(&self, film: &Film) -> rusqlite::Result<bool> {
        let exists: bool = self.conn.query_row("SELECT EXISTS(SELECT 1 FROM films WHERE id=?)", [&film.id], |row| row.get(0))?;
        if exists {
            self.conn.execute("UPDATE films SET rating=COALESCE(?1,rating), watched=MAX(watched,?2), watched_date=COALESCE(?3,watched_date),
                director=COALESCE(?5,director), country=COALESCE(?6,country), genre=COALESCE(?7,genre),
                runtime=COALESCE(?8,runtime), imdb_id=COALESCE(?9,imdb_id), synopsis=COALESCE(?10,synopsis) WHERE id=?4",
                params![film.rating, film.watched as i64, film.watched_date, film.id, film.director, film.country, film.genre, film.runtime, film.imdb_id, film.synopsis])?;
            return Ok(false);
        }
        self.conn.execute("INSERT INTO films(id,title,year,imdb_id,tmdb_id,rating,watched,watched_date,director,country,genre,runtime,synopsis,poster)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![film.id, film.title, film.year, film.imdb_id, film.tmdb_id, film.rating, film.watched as i64, film.watched_date, film.director, film.country, film.genre, film.runtime, film.synopsis, film.poster])?;
        Ok(true)
    }

    pub fn add_diary(&self, entry: &DiaryEntry) -> rusqlite::Result<()> {
        self.conn.execute("INSERT INTO diary(film_id,date,rating,rewatch,review) VALUES(?1,?2,?3,?4,?5)",
            params![entry.film_id, entry.date, entry.rating, entry.rewatch as i64, entry.review])?;
        Ok(())
    }

    pub fn films(&self, search: Option<&str>, watched_only: bool, limit: usize) -> rusqlite::Result<Vec<Film>> {
        let mut statement = self.conn.prepare("SELECT id,title,year,imdb_id,tmdb_id,rating,watched,watched_date,director,country,genre,runtime,synopsis,poster
            FROM films WHERE (?1='' OR title LIKE '%'||?1||'%') AND (?2=0 OR watched=1)
            ORDER BY watched DESC, rating DESC NULLS LAST, title LIMIT ?3")?;
        let rows = statement.query_map(params![search.unwrap_or(""), watched_only as i64, limit as i64], |row| {
            Ok(Film { id: row.get(0)?, title: row.get(1)?, year: row.get(2)?, imdb_id: row.get(3)?, tmdb_id: row.get(4)?,
                rating: row.get(5)?, watched: row.get::<_, i64>(6)? != 0, watched_date: row.get(7)?, director: row.get(8)?,
                country: row.get(9)?, genre: row.get(10)?, runtime: row.get(11)?, synopsis: row.get(12)?, poster: row.get(13)? })
        })?;
        rows.collect()
    }

    pub fn film(&self, id: &str) -> rusqlite::Result<Option<Film>> {
        Ok(self.films(Some(""), false, 100000)?.into_iter().find(|film| film.id == id))
    }

    pub fn stats(&self) -> rusqlite::Result<Stats> {
        let total: i64 = self.conn.query_row("SELECT COUNT(*) FROM films", [], |r| r.get(0))?;
        let watched: i64 = self.conn.query_row("SELECT COUNT(*) FROM films WHERE watched=1", [], |r| r.get(0))?;
        let rated: i64 = self.conn.query_row("SELECT COUNT(*) FROM films WHERE rating IS NOT NULL", [], |r| r.get(0))?;
        let average: f64 = self.conn.query_row("SELECT COALESCE(AVG(rating),0) FROM films", [], |r| r.get(0))?;
        let mut decades = Vec::new();
        let mut stmt = self.conn.prepare("SELECT (year/10)*10 AS decade, COUNT(*) c FROM films GROUP BY decade ORDER BY decade")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? { decades.push((format!("{}s", row.get::<_, i64>(0)?), row.get::<_, i64>(1)? as usize)); }
        let directors = self.grouped("director")?;
        let countries = self.grouped("country")?;
        Ok(Stats { total: total as usize, watched: watched as usize, rated: rated as usize, average_rating: (average * 100.0).round() / 100.0, decades, directors, countries })
    }

    fn grouped(&self, column: &str) -> rusqlite::Result<Vec<(String, usize)>> {
        let sql = format!("SELECT {column}, COUNT(*) c FROM films WHERE {column} IS NOT NULL AND {column} != '' GROUP BY {column} ORDER BY c DESC LIMIT 8");
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? { out.push((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as usize)); }
        Ok(out)
    }

    pub fn save_draft(&self, film_id: &str, style: &str, body: &str, stars: f64, language: &str, spoiler: bool) -> rusqlite::Result<()> {
        self.conn.execute("INSERT INTO drafts(film_id,style,body,stars,language,spoiler) VALUES(?,?,?,?,?,?)",
            params![film_id, style, body, stars, language, spoiler as i64])?;
        Ok(())
    }
}
