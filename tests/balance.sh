#!/bin/sh
# Bots play many runs, several kinds of game at the same time: tests/balance.sh [runs]
# Never more than 8 busy threads, and behind everything else the machine does: four groups of two threads.
set -e
cd "$(dirname "$0")/.."
bin=$(nice -n 15 cargo test -j 8 --release -p sim --test runs --no-run 2>&1 | tee /dev/stderr | sed -n 's/.*(\(.*runs-[0-9a-f]*\)).*/\1/p')
out=$(mktemp -d)
one() { name=$1; shift; env RUNS="${RUNS:-100}" THREADS=2 "$@" nice -n 15 timeout 170 "$bin" balance --exact --nocapture > "$out/$name" 2>&1 || true; }
RUNS=${1:-100}
one solo SKILL=2 GIFTS=1 & one middling SKILL=1 & one party3 PARTY=3 & one talents SKILL=1 TALENTS=5 & 
wait
for f in solo middling party3 talents; do echo "== $f"; grep -E "%|never ended|panicked|TIMEOUT" "$out/$f" | head -${LINES_EACH:-10}; done
[ -z "$GIFTS" ] || grep -E "^[A-Z][A-Za-z]+ +[0-9]+ +[0-9]+%$" "$out/solo"
rm -r "$out"
