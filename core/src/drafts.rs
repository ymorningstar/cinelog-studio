use crate::models::{Draft, Film};

pub fn generate(film: &Film, stars: f64, language: &str, spoiler: bool) -> Vec<Draft> {
    let title = &film.title;
    let year = film.year;
    let genre = film.genre.as_deref().unwrap_or("cinema");
    let director = film.director.as_deref().unwrap_or("the director");
    let _star = if stars >= 4.0 { "loved" } else if stars >= 3.0 { "admired" } else { "kept at a distance" };
    let spoiler_line = if spoiler { " The final scene reframes everything before it." } else { "" };
    if language == "ar" {
        return vec![
            Draft { style: "witty".into(), body: format!("{} ({}) تمشي بثقة {}. {} أحيانًا يترك الكادر يتنفس أكثر من اللازم، لكنك تبقى.{}", title, year, genre, director, spoiler_line) },
            Draft { style: "critic".into(), body: format!("في {} ({})، يبني {} عالماً متماسكاً من {}، لكن السرد يخسر بعضاً من حدته في الثلث الأخير. فيلم يستحق المشاهدة، مع ملاحظة أن الإيقاع ليس للجميع.{}", title, year, director, genre, spoiler_line) },
            Draft { style: "poetic".into(), body: format!("{} ليست حكاية بقدر ما هي ضوء يتسرب من نافذة قطار. {} يترجم الصمت إلى {}، ونحن نخرج وقد تغيّر شيء صغير فينا.{}", title, director, genre, spoiler_line) },
            Draft { style: "oneliner".into(), body: format!("{} ({}): {} — ونجمات {} من خمس.{}", title, year, genre, stars, spoiler_line) },
        ];
    }
    vec![
        Draft { style: "witty".into(), body: format!("{} ({}) is a {} film that walks into the room like it owns the place. {} lets a shot breathe a beat too long, and honestly? I stayed.{}", title, year, genre, director, spoiler_line) },
        Draft { style: "critic".into(), body: format!("{} ({}) finds {} working confidently in {}, though the third act trades some of its edge for resolution. A film worth seeing — with the caveat that its rhythm won't suit every room.{}", title, year, director, genre, spoiler_line) },
        Draft { style: "poetic".into(), body: format!("{} is less a story than light leaking through a train window. {} turns silence into {}, and you leave with something small rearranged.{}", title, director, genre, spoiler_line) },
        Draft { style: "oneliner".into(), body: format!("{} ({}): {}. {} stars out of five.{}", title, year, genre, stars, spoiler_line) },
    ]
}

pub fn record(store: &crate::db::Store, film: &Film, stars: f64, language: &str, spoiler: bool) -> rusqlite::Result<Vec<Draft>> {
    let drafts = generate(film, stars, language, spoiler);
    for draft in &drafts {
        store.save_draft(&film.id, &draft.style, &draft.body, stars, language, spoiler)?;
    }
    Ok(drafts)
}
