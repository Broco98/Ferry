#!/bin/sh
# API 타입(Rust가 원본)을 ts-rs로 TypeScript로 내보낸다. 출력: frontend/src/api/types/
#
#   scripts/ts-types.sh          타입을 다시 만든다
#   scripts/ts-types.sh --check  다시 만든 타입이 git에 올린(스테이지한) 것과 같은지 본다. 다르면 실패한다
#
# 빌드에는 DATABASE_URL의 DB나 .sqlx 캐시가 필요하다(DB 없이: SQLX_OFFLINE=true scripts/ts-types.sh --check).
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
dir=frontend/src/api/types
cd "$root"

# 지운 타입의 낡은 파일이 남지 않게 먼저 지운다.
rm -rf "$dir"
# 내보내기는 lib 단위 테스트(export_bindings_*)다. 통합 테스트는 돌리지 않는다.
cargo test -p ferry --lib export_bindings --quiet >/dev/null

if [ "${1:-}" = "--check" ]; then
    # git diff는 새로 생긴(추적 안 된) 파일을 보지 못하므로 따로 본다.
    untracked=$(git ls-files --others --exclude-standard -- "$dir")
    if ! git diff --quiet -- "$dir" || [ -n "$untracked" ]; then
        echo "ts-rs 타입이 Rust와 다르다. scripts/ts-types.sh로 다시 만들고 커밋한다:" >&2
        git diff --stat -- "$dir" >&2
        [ -n "$untracked" ] && echo "$untracked" >&2
        exit 1
    fi
    echo "ts-rs 타입이 최신이다"
fi
