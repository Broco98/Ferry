-- 발행: 글 번호, 발행일, 발행본.
--
-- 글 번호는 블로그마다 1부터, 글을 처음 발행한 차례로 매긴다. 바뀌지 않고, 지운 글의 번호는 다시 쓰지 않는다(ADR 0018).
-- 그래서 블로그가 다음 번호를 들고 있다가 처음 발행할 때 하나 올린다(카테고리 번호와 같은 모양).
--
-- 발행일은 처음 발행한 날이다. 블로그 시간대(한국 표준시, clock.rs의 BLOG_TIME_ZONE)의 날짜로 적는다.
-- 발행본은 발행할 때 굳힌 제목, 본문, 카테고리와 마지막으로 발행한 때다. 독자는 발행본만 본다.
-- 공개 글의 지금 제목, 본문, 카테고리가 발행본과 다르면 "고친 내용"이 있다.

ALTER TABLE blogs ADD COLUMN next_post_number bigint NOT NULL DEFAULT 1;

ALTER TABLE posts
    ADD COLUMN number                bigint,      -- 처음 발행할 때 매긴다. 초안에는 없다
    ADD COLUMN published_on          date,        -- 처음 발행한 날. 초안에는 없다
    ADD COLUMN published_title       text,
    ADD COLUMN published_body        jsonb,       -- ProseMirror JSON. 공개 페이지가 요청마다 여기서 렌더한다
    ADD COLUMN published_category_id uuid,
    ADD COLUMN published_at          timestamptz, -- 마지막으로 발행한 때
    ADD CONSTRAINT posts_number UNIQUE (blog_id, number),
    -- 발행본의 카테고리도 같은 블로그의 카테고리다. 공개 글이 있는 카테고리는 지울 수 없고(서버가 거절한다),
    -- 비공개 글 발행본의 카테고리는 카테고리를 지울 때 서버가 먼저 비운다(#28).
    ADD CONSTRAINT posts_published_category
        FOREIGN KEY (blog_id, published_category_id) REFERENCES categories (blog_id, id);

-- 홈의 공개 글 목록: 발행일 최신순(같은 날이면 나중에 처음 발행한 글이 위)
CREATE INDEX posts_public ON posts (blog_id, published_on DESC, number DESC) WHERE state = 'public';
-- 카테고리를 지울 때 발행본이 그 카테고리인 글 찾기
CREATE INDEX posts_blog_id_published_category_id ON posts (blog_id, published_category_id);
