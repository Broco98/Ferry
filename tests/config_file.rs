//! 설정 파일: 밖에서 받은 위치에 TOML로 쓰고 다시 읽는다. 비밀이 아닌 것만 담는다.

use ferry::config::{Config, ConfigFile, ConfigStore, PostPropertyIds, PostsDbConfig};

#[test]
fn config_file_saves_to_the_given_place_and_reads_back_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ferry").join("config.toml");
    let file = ConfigFile::at(&path);

    // 아직 연결이나 준비를 하지 않은 컴퓨터: 파일이 없으면 빈 설정이다.
    assert_eq!(file.load().unwrap(), Config::default());

    let config = Config {
        ferry_page_id: Some("f0000000-0000-4000-8000-000000000001".into()),
        threads_redirect_uri: Some("https://example-blog.tistory.com/".into()),
        tistory_blog_name: Some("example-blog".into()),
        posts_db: PostsDbConfig {
            database_id: Some("db000000-0000-4000-8000-000000000001".into()),
            data_source_id: Some("d5000000-0000-4000-8000-000000000001".into()),
            property_ids: Some(PostPropertyIds {
                title: Some("title".into()),
                intro: Some("In%3Ft".into()),
                category: Some("Ca%3Bt".into()),
                tags: Some("Tg%40s".into()),
                tistory: Some("Ts%7Bt".into()),
                threads: Some("Th%7Dr".into()),
                carried_on: Some("Dt%3Ad".into()),
            }),
        },
    };
    file.save(&config).unwrap();

    assert_eq!(ConfigFile::at(&path).load().unwrap(), config);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains(r#"tistory_blog_name = "example-blog""#),
        "{text}"
    );
}

#[test]
fn config_file_written_before_the_posts_db_fields_were_grouped_still_reads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        r#"ferry_page_id = "f0000000-0000-4000-8000-000000000001"
posts_database_id = "db000000-0000-4000-8000-000000000001"
posts_data_source_id = "d5000000-0000-4000-8000-000000000001"
tistory_blog_name = "example-blog"

[post_property_ids]
title = "title"
carried_on = "Dt%3Ad"
"#,
    )
    .unwrap();

    let config = ConfigFile::at(&path).load().unwrap();

    assert_eq!(
        config.posts_db,
        PostsDbConfig {
            database_id: Some("db000000-0000-4000-8000-000000000001".into()),
            data_source_id: Some("d5000000-0000-4000-8000-000000000001".into()),
            property_ids: Some(PostPropertyIds {
                title: Some("title".into()),
                carried_on: Some("Dt%3Ad".into()),
                ..PostPropertyIds::default()
            }),
        }
    );
    assert_eq!(config.tistory_blog_name.as_deref(), Some("example-blog"));
    // 다시 쓸 때도 같은 이름으로 쓴다.
    ConfigFile::at(&path).save(&config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("posts_data_source_id = "), "{text}");
    assert!(text.contains("[post_property_ids]"), "{text}");
}
