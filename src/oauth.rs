//! OAuth `state`: 인증 요청과 돌아온 주소를 짝짓는, 맞히기 어려운 값.
//! 본체는 언제나 이것으로 만든다. 테스트는 고정 값으로 바꾼다.

use security_framework::random::SecRandom;

pub trait StateSource: Send + Sync {
    fn new_state(&self) -> String;
}

/// macOS 보안 난수로 만든 128비트 값(16진수 32자).
pub struct RandomState;

impl StateSource for RandomState {
    fn new_state(&self) -> String {
        let mut bytes = [0u8; 16];
        SecRandom::default()
            .copy_bytes(&mut bytes)
            .expect("macOS 보안 난수");
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
