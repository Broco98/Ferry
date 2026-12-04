#!/bin/sh
# 공개 페이지 CSS를 만든다. 입력: frontend/src/public.css(+ theme.css, server/templates의 클래스). 출력: server/static/public.css
# 서버가 이 파일을 넣어 /assets/public.css로 내므로 커밋한다.
#
#   scripts/public-css.sh          다시 만든다
#   scripts/public-css.sh --check  다시 만든 것이 git에 올린(스테이지한) 것과 같은지 본다. 다르면 실패한다
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out=server/static/public.css
cd "$root"

pnpm -C frontend --silent public-css

if [ "${1:-}" = "--check" ]; then
    if ! git diff --quiet -- "$out" || [ -n "$(git ls-files --others --exclude-standard -- "$out")" ]; then
        echo "공개 페이지 CSS가 템플릿·public.css와 다르다. scripts/public-css.sh로 다시 만들고 커밋한다" >&2
        exit 1
    fi
    echo "공개 페이지 CSS가 최신이다"
fi
