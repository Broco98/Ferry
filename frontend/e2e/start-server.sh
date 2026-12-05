#!/bin/sh
# Playwright webServer: 새 DB를 만들고, 관리 화면을 빌드하고, Rust 서버를 띄운다.
# 값은 playwright.config.ts가 환경 변수로 넘긴다. DB는 `docker compose -p ferry`의 db 서비스에 만든다.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
port=${FERRY_E2E_PORT:?}
db=${FERRY_E2E_DB:?}
db_port=${FERRY_DB_PORT:-5432}
cd "$root"

docker compose -p ferry exec -T db dropdb -U ferry --if-exists --force "$db"
docker compose -p ferry exec -T db createdb -U ferry "$db"

pnpm -C frontend build
# 새 DB에는 아직 표가 없다. 쿼리 검사는 커밋한 .sqlx 캐시로 한다.
# e2e 기능: 테스트 전용 설정 FERRY_LINK_PREVIEW_ALLOW_PRIVATE를 읽는 빌드(배포하는 빌드는 이 값이 있으면 뜨지 않는다).
SQLX_OFFLINE=true cargo build -p ferry --bin ferry --features e2e

media=$(mktemp -d)
export DATABASE_URL="postgres://ferry:ferry@localhost:$db_port/$db"
export FERRY_PASSWORD="$FERRY_E2E_PASSWORD"
export FERRY_BLOG_NAME="$FERRY_E2E_BLOG_NAME"
export FERRY_BLOG_DESCRIPTION="$FERRY_E2E_BLOG_DESCRIPTION"
export FERRY_MEDIA_DIR="$media"
export FERRY_PUBLIC_URL="http://127.0.0.1:$port"
export FERRY_LISTEN="127.0.0.1:$port"
export FERRY_ADMIN_DIR="$root/frontend/dist"
# 링크 미리보기가 E2E의 로컬 가짜 페이지(link-previews.spec.ts가 띄운다)에서는 가져오게 한다.
export FERRY_LINK_PREVIEW_ALLOW_PRIVATE="127.0.0.1:${FERRY_E2E_PAGES_PORT:?}"
exec "$root/target/debug/ferry"
