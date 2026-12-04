-- 카드 목록의 최근 고친 순(커서는 (updated_at, id))
CREATE INDEX cards_blog_id_updated_at ON cards (blog_id, updated_at DESC, id DESC);
