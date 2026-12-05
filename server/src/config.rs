//! 서버 입구 [`crate::app`]이 받는 설정. 실제 실행(`main.rs`가 `.env`에서 읽는다)과 테스트가 같은 것을 쓴다.

use std::{path::PathBuf, sync::Arc};

use sqlx::PgPool;
use url::Url;

use crate::clock::Clock;

pub struct Config {
    /// DB 연결
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    /// 주인 비밀번호(평문). DB에는 Argon2id 해시로만 둔다.
    pub owner_password: String,
    /// 블로그 이름과 소개. 서버가 뜰 때마다 블로그에 다시 맞춘다.
    pub blog_name: String,
    pub blog_description: String,
    /// 서버 주소. https이면 쿠키에 Secure를 붙인다.
    pub public_url: Url,
    /// 그림 보관 폴더
    pub media_dir: PathBuf,
    /// 빌드한 관리 화면 폴더(`index.html`이 든 곳). `/admin`에서 낸다.
    pub admin_dir: PathBuf,
    /// 링크 미리보기를 가져올 HTTP 클라이언트 설정
    pub link_preview: LinkPreviewConfig,
}

/// 링크 미리보기를 가져올 HTTP 클라이언트 설정. 실제 실행은 [`Default`](막는 것을 모두 막는다)를 쓴다.
///
/// 막는 것(설정과 상관없이 늘): http와 https만, 시간 5초, HTML 1MB, 리다이렉트 3번까지.
/// 사설·루프백·링크 로컬 같은 공개되지 않은 IP로는 요청하지 않는다. 처음 주소, 리다이렉트로 옮겨 간 주소,
/// DNS로 푼 IP를 모두 본다.
#[derive(Debug, Clone, Default)]
pub struct LinkPreviewConfig {
    /// 공개되지 않은 IP인데도 요청해도 되는 주소(IP와 포트). 테스트가 로컬 가짜 페이지를 허락할 때만 쓴다.
    /// 주소에 IP를 그대로 쓴 경우에만 맞춰 본다. 이름을 DNS로 푼 IP가 공개되지 않은 IP이면 여기에 있어도 막는다.
    pub allowed_private: Vec<std::net::SocketAddr>,
}
