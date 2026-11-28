//! 바깥 서비스에 보내는 HTTP 클라이언트의 공통 설정: 요청 하나를 기다리는 시간, 연결을 기다리는 시간, User-Agent.
//! 어느 클라이언트도 자동으로 다시 보내지 않는다.

use std::time::Duration;

/// 연결을 맺기까지 기다리는 가장 긴 시간.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// 요청 하나를 `timeout`까지 기다리는 클라이언트의 빌더. 쓰는 쪽이 필요한 것(리다이렉트 등)을 더해 만든다.
pub(crate) fn client_builder(timeout: Duration) -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .timeout(timeout)
        .connect_timeout(CONNECT_TIMEOUT)
        .user_agent(concat!("ferry/", env!("CARGO_PKG_VERSION")))
}
