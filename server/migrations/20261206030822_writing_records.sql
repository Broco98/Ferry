CREATE TABLE writing_records (
    blog_id    uuid   NOT NULL REFERENCES blogs (id) ON DELETE CASCADE,
    written_on date   NOT NULL,
    amount     bigint NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (blog_id, written_on)
);
