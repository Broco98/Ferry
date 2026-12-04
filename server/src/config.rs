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
}
