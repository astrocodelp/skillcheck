#!/usr/bin/env bash
# Compile and run every lesson snippet and print a PASS/FAIL table.
#
# Per lesson directory (NN-slug/):
#   cargo run -q            must succeed; stdout is compared with the
#                           "stdout:" line of expect.txt when there is one
#                           (a literal \n in that line means a newline)
#   cargo test -q           only when expect.txt has "test: ok"
#   fail/ cargo build       must fail, and stderr must contain the code
#                           from the "fail:" line (for example E0382)
#
# Usage: ./check.sh [lesson-prefix ...]     e.g. ./check.sh 02 05
# Needs network access the first time (crates for lessons 07, 14, 15).
set -u
cd "$(dirname "$0")" || exit 2
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/.target}"
export CARGO_TERM_COLOR=never

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

dirs=()
if [ "$#" -gt 0 ]; then
  for p in "$@"; do for d in "$p"*/; do [ -f "$d/Cargo.toml" ] && dirs+=("${d%/}"); done; done
else
  for d in [0-9][0-9]-*/; do [ -f "$d/Cargo.toml" ] && dirs+=("${d%/}"); done
fi

fails=0
printf '%-22s %-8s %-8s %-8s %s\n' lesson run test fail note
printf '%-22s %-8s %-8s %-8s %s\n' ------ --- ---- ---- ----

for d in "${dirs[@]}"; do
  run="-"; tst="-"; fl="-"; note=""
  exp_out=""; has_out=0; exp_fail=""; want_test=0
  if [ -f "$d/expect.txt" ]; then
    line=$(grep -m1 '^stdout: ' "$d/expect.txt" || true)
    if [ -n "$line" ]; then has_out=1; exp_out=${line#stdout: }; fi
    line=$(grep -m1 '^fail: ' "$d/expect.txt" || true)
    [ -n "$line" ] && exp_fail=${line#fail: }
    grep -q '^test: ok' "$d/expect.txt" && want_test=1
  fi

  # 1. run the ok project
  if cargo run -q --manifest-path "$d/Cargo.toml" >"$tmp/out" 2>"$tmp/err"; then
    run=PASS
    if [ "$has_out" -eq 1 ]; then
      want=$(printf '%b' "$exp_out")
      got=$(cat "$tmp/out")
      if [ "$want" != "$got" ]; then
        run=FAIL; note="stdout differs: want [$want] got [$got]"
      fi
    fi
  else
    run=FAIL; note="cargo run failed: $(head -n 3 "$tmp/err" | tr '\n' ' ')"
  fi

  # 2. tests, when asked for
  if [ "$want_test" -eq 1 ]; then
    if cargo test -q --manifest-path "$d/Cargo.toml" >"$tmp/t" 2>&1; then
      tst=PASS
    else
      tst=FAIL; note="$note cargo test failed"
    fi
  fi

  # 3. the failing variant
  if [ -n "$exp_fail" ]; then
    if [ ! -f "$d/fail/Cargo.toml" ]; then
      fl=FAIL; note="$note fail/ missing"
    elif cargo build --manifest-path "$d/fail/Cargo.toml" >"$tmp/fo" 2>"$tmp/fe"; then
      fl=FAIL; note="$note fail/ compiled but should not"
    elif grep -q "$exp_fail" "$tmp/fe"; then
      fl=PASS
    else
      fl=FAIL; note="$note fail/ error lacks $exp_fail"
    fi
  elif [ -d "$d/fail" ]; then
    fl=FAIL; note="$note fail/ exists but expect.txt has no fail: line"
  fi

  res=PASS
  [ "$run" = FAIL ] || [ "$tst" = FAIL ] || [ "$fl" = FAIL ] && res=FAIL
  [ "$res" = FAIL ] && fails=$((fails + 1))
  printf '%-22s %-8s %-8s %-8s %s\n' "$d" "$run" "$tst" "$fl" "$note"
done

echo
if [ "$fails" -eq 0 ]; then echo "all ${#dirs[@]} lessons PASS"; else echo "$fails of ${#dirs[@]} lessons FAIL"; fi
[ "$fails" -eq 0 ]
