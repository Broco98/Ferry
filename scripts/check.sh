#!/bin/sh
# Ferry의 검사를 한곳에서 돌린다. 커밋 전 훅과 CI도 이 파일을 부른다. 자세한 것은 docs/agents/checks.md.
#
#   scripts/check.sh                 모든 검사(all)
#   scripts/check.sh quick           빠른 묶음: fmt, comments, typecheck (커밋 전 훅)
#   scripts/check.sh clippy test     고른 검사만, 적은 차례대로
#
# 검사 이름: fmt clippy test sqlx typecheck types public-css comments e2e
# DB가 필요한 검사(test sqlx e2e)는 DATABASE_URL을 쓴다. 없으면 FERRY_DB_PORT(기본 5432)의 ferry DB다.
# Rust는 커밋한 .sqlx 캐시로 컴파일한다(SQLX_OFFLINE=true, ADR 0019). 캐시가 DB와 맞는지는 sqlx 검사가 본다.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

FERRY_DB_PORT=${FERRY_DB_PORT:-5432}
DATABASE_URL=${DATABASE_URL:-postgres://ferry:ferry@localhost:$FERRY_DB_PORT/ferry}
export FERRY_DB_PORT DATABASE_URL

all="fmt clippy test sqlx typecheck types public-css comments e2e"
quick="fmt comments typecheck"

frontend_ready() {
    [ -d frontend/node_modules ] || pnpm -C frontend install --frozen-lockfile
}

check_fmt() {
    cargo fmt --all --check
}

check_clippy() {
    SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings
}

database_ready() {
    if ! cargo sqlx --version >/dev/null 2>&1; then
        echo "sqlx-cli가 없다: cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features postgres,rustls" >&2
        return 1
    fi
    cargo sqlx database create
}

check_test() {
    database_ready && SQLX_OFFLINE=true cargo test --workspace
}

check_sqlx() {
    database_ready &&
        cargo sqlx migrate run --source server/migrations &&
        cargo sqlx prepare --workspace --check
}

check_typecheck() {
    frontend_ready && pnpm -C frontend typecheck
}

check_types() {
    frontend_ready && SQLX_OFFLINE=true pnpm -C frontend types:check
}

check_public_css() {
    frontend_ready && pnpm -C frontend public-css:check
}

check_comments() {
    frontend_ready &&
        cargo xtask no-comments &&
        pnpm -C frontend lint &&
        pnpm -C frontend lint:test
}

check_e2e() {
    frontend_ready && pnpm -C frontend e2e
}

run() {
    name=$1
    case " $all " in
    *" $name "*) ;;
    *)
        echo "모르는 검사: $name (고를 수 있는 것: $all, quick, all)" >&2
        exit 2
        ;;
    esac
    if [ "${GITHUB_ACTIONS:-}" = true ]; then
        echo "::group::$name"
    else
        echo "==> $name"
    fi
    status=0
    "check_$(echo "$name" | tr - _)" || status=$?
    [ "${GITHUB_ACTIONS:-}" = true ] && echo "::endgroup::"
    if [ "$status" -ne 0 ]; then
        echo "검사 실패: $name. 다시 돌리기: scripts/check.sh $name" >&2
        exit "$status"
    fi
}

[ $# -eq 0 ] && set -- all
for arg in "$@"; do
    case $arg in
    all) for name in $all; do run "$name"; done ;;
    quick) for name in $quick; do run "$name"; done ;;
    *) run "$arg" ;;
    esac
done
echo "검사를 모두 통과했다: $*"
