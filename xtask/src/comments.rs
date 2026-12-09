mod css;
mod rust;
mod sql;
mod template;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    Css,
    Template,
    Sql,
}

const GENERATED: &[&str] = &["frontend/src/api/types/", "server/static/", ".sqlx/"];

const VENDORED_FONTS: &str = "server/fonts/";

const MERGED_MIGRATIONS: &[&str] = &[
    "20261204135305_blogs_owners_sessions.sql",
    "20261204141306_posts.sql",
    "20261204141401_session_expiry.sql",
    "20261204143329_categories.sql",
    "20261204145500_publish.sql",
    "20261204163543_cards.sql",
    "20261204165846_images.sql",
    "20261204165939_cards_updated_at.sql",
    "20261205001602_image_unsaved_uploads.sql",
    "20261205003654_post_has_changes.sql",
];

pub fn language_of(path: &str) -> Option<Language> {
    if GENERATED.iter().any(|prefix| path.starts_with(prefix)) || path.starts_with(VENDORED_FONTS) {
        return None;
    }
    if let Some(name) = path.strip_prefix("server/migrations/")
        && MERGED_MIGRATIONS.contains(&name)
    {
        return None;
    }
    let extension = path.rsplit_once('.').map(|(_, extension)| extension)?;
    match extension {
        "rs" => Some(Language::Rust),
        "css" => Some(Language::Css),
        "html" => Some(Language::Template),
        "sql" => Some(Language::Sql),
        _ => None,
    }
}

pub fn find(language: Language, text: &str) -> Vec<usize> {
    match language {
        Language::Rust => rust::comments(text),
        Language::Css => css::comments(text),
        Language::Template => template::comments(text),
        Language::Sql => sql::comments(text),
    }
}

fn end_of(bytes: &[u8], from: usize, closer: &[u8]) -> usize {
    bytes[from.min(bytes.len())..]
        .windows(closer.len())
        .position(|window| window == closer)
        .map_or(bytes.len(), |at| from + at + closer.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 언어는_확장자로_정한다() {
        assert_eq!(language_of("server/src/lib.rs"), Some(Language::Rust));
        assert_eq!(language_of("xtask/src/main.rs"), Some(Language::Rust));
        assert_eq!(language_of("frontend/src/index.css"), Some(Language::Css));
        assert_eq!(
            language_of("server/templates/home.html"),
            Some(Language::Template)
        );
        assert_eq!(language_of("frontend/index.html"), Some(Language::Template));
        assert_eq!(
            language_of("server/migrations/20270101000000_new.sql"),
            Some(Language::Sql)
        );
    }

    #[test]
    fn 설정_파일과_ts는_이_검사가_보지_않는다() {
        for path in [
            "Cargo.toml",
            "docker-compose.yml",
            "frontend/package.json",
            "scripts/ts-types.sh",
            "frontend/src/main.tsx",
            "GLOSSARY.md",
        ] {
            assert_eq!(language_of(path), None, "{path}");
        }
    }

    #[test]
    fn 생성물은_보지_않는다() {
        for path in [
            "frontend/src/api/types/Card.ts",
            "server/static/public.css",
            ".sqlx/query-0123.json",
        ] {
            assert_eq!(language_of(path), None, "{path}");
        }
    }

    #[test]
    fn 받은_그대로_두는_글꼴_배포_파일은_보지_않는다() {
        assert_eq!(
            language_of("server/fonts/pretendard-1.3.9/pretendardvariable-dynamic-subset.css"),
            None
        );
    }

    #[test]
    fn 이미_합친_마이그레이션은_체크섬이_바뀌지_않게_보지_않는다() {
        for name in MERGED_MIGRATIONS {
            assert_eq!(language_of(&format!("server/migrations/{name}")), None);
        }
    }

    #[test]
    fn 이미_합친_마이그레이션_목록은_저장소의_파일과_같다() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../server/migrations");
        for name in MERGED_MIGRATIONS {
            assert!(folder.join(name).is_file(), "{name}");
        }
    }
}
