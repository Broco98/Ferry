-- 고친 내용: 공개 글의 지금 제목, 본문, 카테고리 중 하나라도 발행본과 다르다.
-- 글을 읽는 쿼리마다 같은 식을 적던 것을 한 곳(생성 열)에 둔다. 글 행을 바꿀 때마다 PostgreSQL이 다시 센다.
-- 본문(jsonb)은 키 차례와 상관없이 비교한다.
ALTER TABLE posts
    ADD COLUMN has_changes boolean NOT NULL GENERATED ALWAYS AS (
        state = 'public'
        AND (title, body, category_id)
            IS DISTINCT FROM (published_title, published_body, published_category_id)
    ) STORED;
