//! 비밀값 저장소. 비밀값은 이 컴퓨터의 macOS 키체인에만 둔다.
//! 채팅, git, 설정 파일에는 남기지 않는다. 테스트는 메모리 저장소로 바꾼다.

/// 키체인 항목 하나. service는 [`SERVICE`], account는 [`SecretKey::account`]다.
///
/// 항목 수를 줄이려고 한 서비스의 값은 한 항목에 묶는다(예: Threads는 JSON 한 덩어리).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecretKey {
    /// Notion 연동 토큰
    NotionToken,
    /// Threads 앱 ID·secret·장기 토큰·발급 시각·사용자 ID
    Threads,
    /// 티스토리 세션 쿠키
    TistorySession,
}

impl SecretKey {
    pub fn account(self) -> &'static str {
        match self {
            Self::NotionToken => "notion-token",
            Self::Threads => "threads",
            Self::TistorySession => "tistory-session",
        }
    }
}

pub const SERVICE: &str = "ferry";

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("키체인 오류: {0}")]
    Platform(String),
    #[error("키체인 값이 UTF-8이 아니다")]
    NotUtf8,
}

/// 없는 값은 `Ok(None)`이다. `set`은 있으면 덮어쓴다.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: SecretKey) -> Result<Option<String>, SecretError>;
    fn set(&self, key: SecretKey, value: &str) -> Result<(), SecretError>;
}

/// macOS 로그인 키체인.
pub struct Keychain;

/// errSecItemNotFound
const ERR_SEC_ITEM_NOT_FOUND: i32 = -25300;

impl SecretStore for Keychain {
    fn get(&self, key: SecretKey) -> Result<Option<String>, SecretError> {
        use security_framework::passwords::{PasswordOptions, generic_password};
        match generic_password(PasswordOptions::new_generic_password(
            SERVICE,
            key.account(),
        )) {
            Ok(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| SecretError::NotUtf8),
            Err(e) if e.code() == ERR_SEC_ITEM_NOT_FOUND => Ok(None),
            Err(e) => Err(SecretError::Platform(e.to_string())),
        }
    }

    fn set(&self, key: SecretKey, value: &str) -> Result<(), SecretError> {
        security_framework::passwords::set_generic_password(
            SERVICE,
            key.account(),
            value.as_bytes(),
        )
        .map_err(|e| SecretError::Platform(e.to_string()))
    }
}
