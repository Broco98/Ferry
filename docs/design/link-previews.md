# 링크 미리보기

## 메모에 넣기

- 메모에 주소 하나만 붙여 넣으면(붙여 넣은 글자 전체가 http, https 주소) 링크와 그 문단 아래의 링크 미리보기가 생긴다. 글자 사이의 주소는 Tiptap의 linkOnPaste가 링크로만 만든다.
- 미리보기는 붙여 넣을 때 한 번만 가져와 메모에 굳힌다. 원래 페이지가 바뀌거나 사라져도 다시 가져오지 않는다.
- 관리 화면은 미리보기 요청이 실패해도(연결 끊김 등) 던지지 않고 주소만 든 미리보기를 돌려준다(`fetchLinkPreviewOrUrlOnly`). 메모에는 주소라도 남긴다.
- API 응답 `LinkPreview`의 필드 이름(`url`, `title`, `site_name`, `image_url`)은 메모의 `linkPreview` 노드 속성 이름과 같다. 관리 화면이 응답을 그대로 노드 속성으로 쓰므로, 응답을 바꾸면 `content/memo.rs`의 메모 검사도 고친다.
- 대표 그림(`image_url`)은 내려받아 보관하지 않고 원래 사이트의 주소를 그대로 쓴다.

## 서버 안쪽으로 가는 요청 막기

링크 미리보기는 서버가 남의 주소로 요청을 보내는 일이다. 서버 안쪽(루프백, 사설망, 클라우드 메타데이터 `169.254.169.254` 같은 링크 로컬)으로 가는 주소를 두 곳에서 막는다.

- 주소에 IP를 그대로 쓰면 `Addresses::may_request_before_dns`가 처음 주소와 리다이렉트마다 본다. reqwest는 IP 주소를 DNS 리졸버에 넘기지 않기 때문이다.
- 이름(도메인)은 `PublicOnly` 리졸버가 DNS로 푼 IP를 거르고, 연결은 거른 IP로만 한다. 그래서 검사한 뒤 DNS 답이 바뀌어도(DNS 리바인딩) 안쪽으로 가지 않는다.
- 클라이언트는 `no_proxy()`다. 프록시를 거치면 연결할 IP를 이 서버가 고르지 못해 IP 검사가 쓸모없어진다.
- `allowed_private_literal_addrs`(`FERRY_LINK_PREVIEW_ALLOW_PRIVATE`)는 E2E의 로컬 가짜 페이지를 위한 것이다. IP를 그대로 쓴 주소에만 통하고, 이름이 공개되지 않은 IP로 풀리면 여기에 있어도 막는다. 켜면 서버가 사설 IP로 요청을 보낼 수 있으므로 `e2e` 기능으로 빌드한 서버(`frontend/e2e/start-server.sh`)만 이 설정을 읽고, 다른 빌드는 이 값이 있으면 뜨지 않는다.

## 페이지 읽기

- 문자 집합은 BOM, Content-Type, 앞 1024바이트의 `<meta charset>`, UTF-8 차례로 정한다. BOM은 `encoding_rs`의 `decode`가 먼저 본다.
- `scraper::Html`은 `Send`가 아니다. HTML을 읽는 일은 `.await` 없는 `read_page` 안에서 끝낸다.
