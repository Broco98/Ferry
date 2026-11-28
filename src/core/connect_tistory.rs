//! 티스토리 연결: Ferry 전용 Chrome 창에서 broco가 카카오로 로그인하면 티스토리 세션 쿠키를 키체인에 넣고,
//! 내 블로그 목록에서 나를 블로그 하나를 고르게 해 그 이름을 설정 파일에 둔다.
//!
//! - 카카오 비밀번호는 Ferry를 거치지 않는다. broco가 창에 직접 넣는다.
//! - 세션을 사람 없이 다시 받는 기능은 없다(ADR 0012). 세션이 끊기면 broco가 창에서 다시 로그인한다.
//! - `ferry connect tistory`는 로그인을 기다린다([`Ferry::connect_tistory`]).
//!   나르기는 창만 띄우고 바로 돌아간다([`Ferry::open_tistory_login`]).

use super::{Error, Ferry};
use crate::{
    secrets::SecretKey,
    tistory::{Blog, TistoryError},
};

impl Ferry {
    /// Ferry 전용 Chrome 창을 띄우고 broco가 로그인을 마칠 때까지 기다린다.
    /// 그 세션으로 내 블로그 목록을 받아 세션이 맞는지 확인한 뒤 세션 쿠키를 키체인에 넣고, 목록을 돌려준다.
    /// 목록에서 고른 블로그는 [`Ferry::choose_tistory_blog`]로 설정 파일에 둔다.
    pub async fn connect_tistory(&self) -> Result<Vec<Blog>, Error> {
        let login = self.out.tistory.login_window.open().await?;
        let session = login.await?;
        let blogs = self
            .tistory_with(&session)
            .my_blogs()
            .await
            .map_err(|e| match e {
                TistoryError::SessionExpired => Error::TistorySessionRejected,
                e => e.into(),
            })?;
        self.out.secrets.set(SecretKey::TistorySession, &session)?;
        if blogs.is_empty() {
            return Err(Error::NoTistoryBlog);
        }
        Ok(blogs)
    }

    /// Ferry 전용 Chrome 창만 띄우고, broco의 로그인을 기다리지 않고 바로 돌아온다.
    /// 나르기가 세션 끊김을 만났을 때 쓴다. broco가 창에서 로그인을 마치면 뒤에서 세션 쿠키를 키체인에 넣는다.
    /// 나를 블로그는 이미 골라 둔 것을 그대로 쓴다.
    pub async fn open_tistory_login(&self) -> Result<(), Error> {
        let login = self.out.tistory.login_window.open().await?;
        let secrets = self.out.secrets.clone();
        tokio::spawn(async move {
            // 알릴 사람이 없으므로 stderr에만 남긴다(MCP 서버의 stdout은 프로토콜 전용이다).
            match login.await {
                Ok(session) => {
                    if let Err(e) = secrets.set(SecretKey::TistorySession, &session) {
                        eprintln!("티스토리 세션을 키체인에 넣지 못했다: {e}");
                    }
                }
                Err(e) => eprintln!("티스토리 로그인: {e}"),
            }
        });
        Ok(())
    }

    /// [`Ferry::connect_tistory`]가 돌려준 목록에서 고른 블로그를 나를 블로그로 설정 파일에 둔다.
    pub fn choose_tistory_blog(&self, blog: &Blog) -> Result<(), Error> {
        let mut config = self.out.config.load()?;
        config.tistory_blog_name = Some(blog.name.clone());
        self.out.config.save(&config)?;
        Ok(())
    }
}
