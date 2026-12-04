-- 그림: 주인이 올린 그림 하나. 파일은 storage 경계 뒤(첫 버전은 서버 디스크의 블로그별 폴더)에 있고,
-- 이 표는 블로그에 어떤 그림이 있는지와 그 크기다. 그림 주소는 /media/<file_name>이다.

CREATE TABLE images (
    id         uuid        PRIMARY KEY,
    blog_id    uuid        NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    file_name  text        NOT NULL,          -- <내용 해시(SHA-256, 소문자 hex)>.<확장자(jpg, png, webp, gif)>
    width      integer     NOT NULL,          -- 올릴 때 헤더에서 읽은 가로·세로(픽셀)
    height     integer     NOT NULL,
    created_at timestamptz NOT NULL,
    -- 그림 사용 기록이 (blog_id, image_id)로 가리켜, 같은 블로그의 그림만 가리키게 한다.
    CONSTRAINT images_blog_id_id UNIQUE (blog_id, id),
    -- 블로그 안에서 같은 그림은 하나로 보관한다.
    CONSTRAINT images_file_name UNIQUE (blog_id, file_name)
);

-- 그림을 쓰는 문서의 종류: 영감 카드(메모), 글의 지금 본문, 글의 발행본.
CREATE TYPE image_use_kind AS ENUM ('card', 'post_body', 'post_published');

-- 그림 사용 기록: 어느 문서가 어느 그림을 쓰는지. 문서를 저장(발행)할 때마다 그 문서의 기록을 다시 적는다.
-- 카드나 글을 지울 때, 사용 기록이 하나도 남지 않는 그림의 파일과 행을 지운다.
CREATE TABLE image_uses (
    blog_id  uuid           NOT NULL,
    image_id uuid           NOT NULL,
    kind     image_use_kind NOT NULL,
    card_id  uuid           REFERENCES cards (id) ON DELETE CASCADE,   -- kind = 'card'일 때만
    post_id  uuid           REFERENCES posts (id) ON DELETE CASCADE,   -- kind = 'post_body', 'post_published'일 때만
    CONSTRAINT image_uses_image FOREIGN KEY (blog_id, image_id) REFERENCES images (blog_id, id),
    CONSTRAINT image_uses_document CHECK (
        (kind = 'card') = (card_id IS NOT NULL) AND (kind <> 'card') = (post_id IS NOT NULL)
    ),
    CONSTRAINT image_uses_once UNIQUE NULLS NOT DISTINCT (image_id, kind, card_id, post_id)
);

-- 문서의 기록을 다시 적거나 지울 때
CREATE INDEX image_uses_card_id ON image_uses (card_id) WHERE card_id IS NOT NULL;
CREATE INDEX image_uses_post_id ON image_uses (post_id) WHERE post_id IS NOT NULL;
