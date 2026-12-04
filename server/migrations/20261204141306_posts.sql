-- 글. 언제나 초안, 공개, 비공개 중 한 상태에 있다.
-- 글 번호, 발행일, 발행본은 발행 티켓(#27)이 더한다.

CREATE TYPE post_state AS ENUM ('draft', 'public', 'private');

CREATE TABLE posts (
    id          uuid        PRIMARY KEY,
    blog_id     uuid        NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    state       post_state  NOT NULL,
    title       text        NOT NULL,
    body        jsonb       NOT NULL, -- ProseMirror JSON(Tiptap 문서). 원본이다(ADR 0015)
    category_id uuid,                 -- 카테고리 관리 티켓(#26)이 categories를 만들며 참조를 더한다
    version     bigint      NOT NULL,
    created_at  timestamptz NOT NULL,
    updated_at  timestamptz NOT NULL
);

-- 글 목록: 블로그마다 최근 고친 순
CREATE INDEX posts_blog_id_updated_at ON posts (blog_id, updated_at DESC, id DESC);
