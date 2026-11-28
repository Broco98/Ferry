//! 브라우저로 주소 열기. 본체는 언제나 이것으로 연다. 테스트는 연 주소를 기록만 하는 가짜로 바꾼다.

use url::Url;

pub trait Browser: Send + Sync {
    fn open(&self, url: &Url) -> std::io::Result<()>;
}

/// 이 Mac의 기본 브라우저. `open` 명령으로 연다.
pub struct SystemBrowser;

impl Browser for SystemBrowser {
    fn open(&self, url: &Url) -> std::io::Result<()> {
        let status = std::process::Command::new("/usr/bin/open")
            .arg(url.as_str())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!("open이 {status}로 끝났다")))
        }
    }
}
