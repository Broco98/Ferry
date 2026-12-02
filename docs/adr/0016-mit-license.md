---
status: accepted
---

# Ferry는 MIT 라이선스로 공개한다

Ferry 저장소는 MIT 라이선스로 공개한다. 누구나 부담 없이 가져다 쓰고 고칠 수 있는 쪽을 골랐다.

## Considered Options

- AGPL-3.0: 고친 Ferry로 호스팅 서비스를 하면 소스를 공개해야 해서, 남이 그대로 가져다 유료 호스팅으로 경쟁하기 어렵다(WriteFreely 방식). 대신 가져다 쓰는 쪽, 특히 회사가 꺼린다.
- Apache-2.0: MIT처럼 자유롭고 특허 조항이 더해진다.

## Consequences

- 남이 Ferry로 유료 호스팅을 해도 막을 수 없다. broco의 클라우드가 내세울 것은 코드가 아니라 운영(가입, 도메인, 백업, 연결 관리)이다. Ghost와 같은 방식이다.
- 함께 배포하는 의존성은 MIT와 같이 배포할 수 있는 라이선스여야 한다. GPL 의존성(BlockNote의 `xl-` 확장 같은 것)은 넣지 않는다.
- 클라우드 전용 코드(가입, 결제)를 공개 저장소에 둘지는 클라우드를 만들 때 정한다.
- 저장소 루트에 `LICENSE`를 두고, `Cargo.toml`과 `package.json`에도 라이선스를 적는다.
