#!/bin/bash
# Exercise the original comparison without substituting the small Chromium fixture.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
comp=${FRAMEFOLD_COMPOSITION:-"$root/../glossa/brag-output/composition"}
ref=${FRAMEFOLD_REFERENCE:-/var/tmp/hf-seq}
if [[ ! -s "$comp/index.html" ]]; then
    echo 'Missing Glossa composition. Set FRAMEFOLD_COMPOSITION to the original composition directory.' >&2
    exit 2
fi
comp=$(cd "$comp" && pwd -P)
if [[ "$comp" == "$(cd "$root/tests/visual" && pwd -P)" ]] || cmp -s "$comp/index.html" "$root/tests/visual/index.html" || cmp -s "$comp/index.html" "$root/tests/visual/catalogue/index.html"; then
    echo 'The demonstration fixture cannot serve as the historical Glossa input.' >&2
    exit 2
fi
case ${1:-verify} in
    render)
        : "${HYPERFRAMES_CLI:?Supply the path to the reviewed hyperframes.mjs}"
        [[ ! -e "$ref" ]] || { echo 'Choose a new FRAMEFOLD_REFERENCE directory for regenerated frames.' >&2; exit 2; }
        node "$HYPERFRAMES_CLI" render "$comp" --format png-sequence -o "$ref"
        echo 'Checking newly generated reference frames. This run does not certify historical identity.' >&2
        ;;
    verify) ;;
    *) echo 'usage: glossa.sh [verify|render]' >&2; exit 2 ;;
esac
[[ -d "$ref" ]] || { echo 'Missing original PNG sequence. Set FRAMEFOLD_REFERENCE.' >&2; exit 2; }
ref=$(cd "$ref" && pwd -P)
for n in 1 30 60 105 150 210 240 300 360 420 480 510 540 570 599; do
    printf -v name 'frame_%06d.png' "$n"
    [[ -s "$ref/$name" ]] || { echo "Missing $name" >&2; exit 2; }
    if cmp -s "$ref/$name" "$root/tests/visual/reference/$name"; then
        echo "Unexpected demonstration reference $name" >&2
        exit 2
    fi
done
# Emit a reproducible inventory. Only a separately trusted inventory can
# establish that an input archive is identical to the historical one.
receipt=$(mktemp)
trap 'rm -f "$receipt"' EXIT
{
    echo '[composition]'
    (cd "$comp"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum)
    echo '[references]'
    (cd "$ref"; sha256sum frame_*.png)
} >"$receipt"
if [[ -n ${FRAMEFOLD_GLOSSA_MANIFEST:-} ]]; then
    cmp "$FRAMEFOLD_GLOSSA_MANIFEST" "$receipt"
else
    echo 'No historical manifest supplied. Verifying rendering only.' >&2
fi
cd "$root"
FRAMEFOLD_COMPOSITION="$comp" FRAMEFOLD_REFERENCE="$ref" cargo test --locked --features js --test parity -- --nocapture >&2
cat "$receipt"
