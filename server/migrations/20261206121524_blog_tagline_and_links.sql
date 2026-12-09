ALTER TABLE blogs
    ADD COLUMN tagline text NOT NULL DEFAULT '',
    ADD COLUMN threads_url text NOT NULL DEFAULT '',
    ADD COLUMN github_url text NOT NULL DEFAULT '';

ALTER TABLE blogs
    ALTER COLUMN tagline DROP DEFAULT,
    ALTER COLUMN threads_url DROP DEFAULT,
    ALTER COLUMN github_url DROP DEFAULT;
