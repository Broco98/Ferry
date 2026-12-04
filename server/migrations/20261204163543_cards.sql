-- 영감 카드: 주인이 떠오른 생각을 제목, 태그, 메모로 적어 둔 카드 하나. 주인만 본다.

CREATE TABLE cards (
    id          uuid        PRIMARY KEY,
    blog_id     uuid        NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    title       text        NOT NULL,          -- 비어 있지 않다(서비스가 검사한다)
    tags        text[]      NOT NULL,          -- 앞뒤 공백을 지우고 겹치지 않게 한 태그들(붙인 차례)
    memo        jsonb       NOT NULL,          -- ProseMirror JSON(메모 에디터의 Tiptap 문서). 원본이다
    search_text text        NOT NULL,          -- 메모에서 글자만 뽑은 것(검색용). 저장할 때마다 다시 뽑는다
    version     bigint      NOT NULL,
    created_at  timestamptz NOT NULL,
    updated_at  timestamptz NOT NULL
);

-- 카드 목록: 블로그마다 최근 만든 순(커서는 (created_at, id))
CREATE INDEX cards_blog_id_created_at ON cards (blog_id, created_at DESC, id DESC);

-- 태그로 거르기(고른 태그를 모두 가진 카드: tags @> ...)
CREATE INDEX cards_tags ON cards USING GIN (tags);
