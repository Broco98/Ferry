//! 설정 파일. 비밀이 아닌 것만 담는다(비밀값은 `secrets`의 키체인에 둔다).
//! 컴퓨터마다 따로 있고, git에 넣지 않는다. 위치는 `~/Library/Application Support/ferry/config.toml`이다.
//! 본체는 [`ConfigStore`]로 밖에서 받는다. 테스트는 메모리 저장소로 바꾼다.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// 설정 파일 전체. 모든 칸이 비어 있을 수 있다(아직 연결이나 준비를 하지 않은 컴퓨터).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Ferry 페이지의 페이지 ID
    pub ferry_page_id: Option<String>,
    /// Meta 앱에 등록한 Threads redirect 주소(HTTPS)
    pub threads_redirect_uri: Option<String>,
    /// 나를 티스토리 블로그 이름(`{이름}.tistory.com`)
    pub tistory_blog_name: Option<String>,
    /// 이 컴퓨터가 쓰는 글 DB. 파일에는 묶지 않고 예전 이름 그대로 쓴다. 속성 ID 대응표가 TOML 표(table)라
    /// 값 뒤에 와야 하므로 마지막에 둔다
    #[serde(flatten)]
    pub posts_db: PostsDbConfig,
}

/// 이 컴퓨터가 쓰는 글 DB의 ID들. 셋은 함께 정해지고 함께 지워진다.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PostsDbConfig {
    /// 글 DB(database, 컨테이너)의 ID
    #[serde(rename = "posts_database_id")]
    pub database_id: Option<String>,
    /// 글 DB의 data source ID. 속성 스키마가 여기에 있다
    #[serde(rename = "posts_data_source_id")]
    pub data_source_id: Option<String>,
    /// 글 DB 속성 ID 대응표
    #[serde(rename = "post_property_ids")]
    pub property_ids: Option<PostPropertyIds>,
}

/// 규격 일곱 속성 → 글 DB의 속성 ID. 속성은 이름이 아니라 이 ID로 찾는다.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PostPropertyIds {
    /// 제목(제목 속성의 ID는 언제나 `title`이다)
    pub title: Option<String>,
    /// 소개 문구
    pub intro: Option<String>,
    /// 카테고리
    pub category: Option<String>,
    /// 태그
    pub tags: Option<String>,
    /// 티스토리(나른 글 주소)
    pub tistory: Option<String>,
    /// Threads(나른 글 주소)
    pub threads: Option<String>,
    /// 나른 날짜
    pub carried_on: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("설정 파일을 둘 곳(~/Library/Application Support)을 찾지 못했다")]
    NoConfigDir,
    #[error("설정 파일 {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("설정 파일 {path}의 형식이 틀렸다: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("설정을 TOML로 쓰지 못했다: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// 설정을 읽고 쓰는 곳. 없는 설정은 [`Config::default`]로 읽는다.
pub trait ConfigStore: Send + Sync {
    fn load(&self) -> Result<Config, ConfigError>;
    fn save(&self, config: &Config) -> Result<(), ConfigError>;
}

/// TOML 설정 파일. 위치는 밖에서 받는다.
pub struct ConfigFile {
    path: PathBuf,
}

impl ConfigFile {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// `~/Library/Application Support/ferry/config.toml`
    pub fn default_location() -> Result<Self, ConfigError> {
        dirs::config_dir()
            .map(|dir| Self::at(dir.join("ferry").join("config.toml")))
            .ok_or(ConfigError::NoConfigDir)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn io(&self) -> impl FnOnce(std::io::Error) -> ConfigError + '_ {
        |source| ConfigError::Io {
            path: self.path.clone(),
            source,
        }
    }
}

impl ConfigStore for ConfigFile {
    fn load(&self) -> Result<Config, ConfigError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => toml::from_str(&text).map_err(|source| ConfigError::Parse {
                path: self.path.clone(),
                source,
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(self.io()(e)),
        }
    }

    /// 옆에 임시 파일을 쓰고 이름을 바꿔, 중간에 멈춰도 반쯤 쓴 파일이 남지 않게 한다.
    fn save(&self, config: &Config) -> Result<(), ConfigError> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(self.io())?;
        }
        let text = toml::to_string_pretty(config)?;
        let tmp = self.path.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(self.io())?;
        std::fs::rename(&tmp, &self.path).map_err(self.io())
    }
}
