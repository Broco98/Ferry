-- 카테고리. 주인이 만들어 글을 나누는 묶음이고, 하위 카테고리를 두어 3단계까지 나눈다.
-- 3단계 제한은 서버(services/categories.rs)가 지킨다. 카테고리 옮기기는 없으므로 단계는 만든 뒤 바뀌지 않는다.
--
-- 카테고리 번호는 블로그마다 1부터 만들 때 차례로 매기고, 바꾸지 않고, 지운 번호는 다시 쓰지 않는다(ADR 0018).
-- 그래서 블로그가 다음 번호를 들고 있다가 카테고리를 만들 때 같은 문장 안에서 하나 올린다.

ALTER TABLE blogs ADD COLUMN next_category_number bigint NOT NULL DEFAULT 1;

CREATE TABLE categories (
    id         uuid        PRIMARY KEY,
    blog_id    uuid        NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    number     bigint      NOT NULL,
    name       text        NOT NULL,
    parent_id  uuid,                  -- 비어 있으면 맨 위 카테고리
    created_at timestamptz NOT NULL,
    -- 다른 표가 (blog_id, id)로 가리켜, 같은 블로그의 카테고리만 가리키게 한다.
    CONSTRAINT categories_blog_id_id UNIQUE (blog_id, id),
    CONSTRAINT categories_number UNIQUE (blog_id, number),
    -- 상위 카테고리는 같은 블로그에 있다. 하위 카테고리가 남아 있으면 지울 수 없다.
    CONSTRAINT categories_parent FOREIGN KEY (blog_id, parent_id) REFERENCES categories (blog_id, id),
    -- 같은 상위 카테고리 아래에서(맨 위 카테고리끼리도) 이름이 겹치지 않는다.
    CONSTRAINT categories_sibling_name UNIQUE NULLS NOT DISTINCT (blog_id, parent_id, name)
);

-- 글의 카테고리는 같은 블로그의 카테고리다. 카테고리를 지울 때 서버가 먼저 글의 카테고리를 비운다.
ALTER TABLE posts
    ADD CONSTRAINT posts_category FOREIGN KEY (blog_id, category_id) REFERENCES categories (blog_id, id);

CREATE INDEX posts_blog_id_category_id ON posts (blog_id, category_id);
