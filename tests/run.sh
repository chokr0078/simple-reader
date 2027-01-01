#!/bin/sh
# 창 시험 여덟 부분을 동시에 돌린다.  sh tests/run.sh <결과 폴더>
# 창이 화면에 뜬다. 다른 데스크톱에서 돌려 주는 명령이 있으면 HIDE 에 적는다.
[ -n "$1" ] || { echo '결과 폴더를 적어 주세요'; exit 1; }
cd "$(dirname "$0")/.."; O="$1"; mkdir -p "$O"
for p in 쪽 모양 스킨 정리 기억 창 사진 독자; do ($HIDE python -X utf8 tests/window_check.py $p "$O" > "$O/$p.log" 2>&1; echo "끝 $?" >> "$O/$p.log") & done; wait
for p in 쪽 모양 스킨 정리 기억 창 사진 독자; do echo "== $p 통과 $(grep -c '^통과' "$O/$p.log")"; grep -v '^통과' "$O/$p.log"; done
