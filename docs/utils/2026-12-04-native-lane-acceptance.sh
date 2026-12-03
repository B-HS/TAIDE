#!/bin/bash
set -u
LANE=${1:?lane key}
BASE=${2:?lane base commit}
WORKTREE=${3:-/Users/hyunseokbyun/development/TAIDE-lanes/$LANE}
STATUS=0
section() {
    echo
    echo "== $1"
}
flag() {
    echo "CHECK: $1"
    STATUS=1
}
added_lines() {
    git -C "$WORKTREE" diff "$BASE" --unified=0 -- "$@" | grep '^+' | grep -v '^+++'
}

section "변경 범위"
git -C "$WORKTREE" status --short | awk '{print $2}' | sed -E 's|^(native/[^/]+)/.*|\1|; s|^(crates/[^/]+)/.*|\1|; s|^docs/.*|docs|' | sort | uniq -c
git -C "$WORKTREE" diff "$BASE" --stat | tail -1

section "Cargo 파일 변경 (지시문이 허용한 것만 있어야 함)"
CARGO=$(git -C "$WORKTREE" status --short -- '*Cargo.toml' '*Cargo.lock')
if [ -n "$CARGO" ]; then
    echo "$CARGO"
    flag "Cargo 파일이 바뀌었습니다. 지시문의 허용 범위와 대조합니다."
else
    echo "없음"
fi

section "native/taide-remote-web 변경 (원격 클라이언트 lane 이 아니면 없어야 함)"
REMOTE=$(git -C "$WORKTREE" status --short -- native/taide-remote-web)
if [ -n "$REMOTE" ]; then
    echo "$REMOTE" | head -20
    case "$LANE" in
    rw-*) echo "원격 클라이언트 lane 이므로 허용 범위 안인지 사양과 대조합니다." ;;
    *) flag "원격 클라이언트 lane 이 아닌데 remote-web 이 바뀌었습니다." ;;
    esac
else
    echo "없음"
fi

section "추가된 줄의 우회 흔적 (모두 없어야 함)"
BYPASS=$(added_lines '*.rs' | grep -nE '#\[(allow|expect|ignore)|#!\[allow|todo!\(|unimplemented!\(|dbg!\(' | head -20)
if [ -n "$BYPASS" ]; then
    echo "$BYPASS"
    flag "allow·expect·ignore·todo·dbg 가 추가됐습니다."
else
    echo "없음"
fi

section "추가된 코드 주석 (공개 API 의 /// 영어 doc 만 허용)"
COMMENTS=$(added_lines '*.rs' | grep -nE '^\+\s*//' | grep -vE '^\+?[0-9]*:?\+\s*///' | head -20)
if [ -n "$COMMENTS" ]; then
    echo "$COMMENTS"
    flag "// 주석이 추가됐습니다."
else
    echo "없음"
fi
DOCS=$(added_lines '*.rs' | grep -cE '^\+\s*///')
echo "추가된 /// 줄 수: $DOCS (공개 API 의 영어 doc 인지 눈으로 확인)"

section "보조 script 의 lane worktree 절대 경로 (없어야 함)"
PATHS=$(git -C "$WORKTREE" status --short -- docs/utils scripts | awk '{print $2}' | while read -r file; do
    [ -f "$WORKTREE/$file" ] && grep -ln "TAIDE-lanes/$LANE" "$WORKTREE/$file"
done)
if [ -n "$PATHS" ]; then
    echo "$PATHS"
    flag "script 가 lane worktree 절대 경로를 씁니다."
else
    echo "없음"
fi

section "QA 문서"
QA=$(git -C "$WORKTREE" status --short -- docs/quality-assurance | awk '{print $2}')
if [ -n "$QA" ]; then
    echo "$QA"
else
    flag "QA 문서 변경이 없습니다."
fi

section "기능표 변경 행"
git -C "$WORKTREE" diff "$BASE" --unified=0 -- docs/quality-assurance/2026-10-09-native-function-matrix.md | grep -E '^\+\| [a-z-]+-[0-9]+' | cut -c1-140

echo
if [ "$STATUS" = 0 ]; then
    echo "기계 확인 통과. 리뷰 판정과 검사 결과는 따로 확인합니다."
else
    echo "CHECK 줄을 하나씩 확인합니다(허용된 변경이면 근거를 병합 기록에 적음)."
fi
exit "$STATUS"
