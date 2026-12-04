-- 세션은 끝나는 시각을 가진다. 로그인하면 30일 뒤이고, 로그인된 요청이 오면 그때부터 30일로 미룬다.
-- 이미 있던 세션은 만든 때부터 30일로 둔다.

ALTER TABLE sessions ADD COLUMN expires_at timestamptz;
UPDATE sessions SET expires_at = created_at + interval '30 days';
ALTER TABLE sessions ALTER COLUMN expires_at SET NOT NULL;
