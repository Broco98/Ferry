-- 블로그, 주인, 세션.
-- 모든 표는 블로그 ID를 가진다(ADR 0017). 안쪽 ID는 UUID v7이고 서버가 만들어 넣는다(ADR 0018).
-- 시각은 서버의 시계에서 얻어 넣는다. 그래서 DEFAULT now()를 두지 않는다.

CREATE TABLE blogs (
    id          uuid        PRIMARY KEY,
    name        text        NOT NULL,
    description text        NOT NULL,
    created_at  timestamptz NOT NULL
);

-- 지금은 블로그마다 주인이 한 명이다.
CREATE TABLE owners (
    id            uuid        PRIMARY KEY,
    blog_id       uuid        NOT NULL UNIQUE REFERENCES blogs (id) ON DELETE CASCADE,
    password_hash text        NOT NULL, -- Argon2id PHC 문자열. 비밀번호 자체는 두지 않는다
    created_at    timestamptz NOT NULL
);

CREATE TABLE sessions (
    id         uuid        PRIMARY KEY,
    blog_id    uuid        NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    owner_id   uuid        NOT NULL REFERENCES owners (id) ON DELETE CASCADE,
    token_hash bytea       NOT NULL UNIQUE, -- SHA-256(쿠키 값). 토큰 자체는 두지 않는다
    created_at timestamptz NOT NULL
);

CREATE INDEX sessions_blog_id ON sessions (blog_id);
