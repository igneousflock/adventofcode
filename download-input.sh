#!/usr/bin/env bash
# Download the puzzle input for a given day into inputs/day_NN.txt.
#
# Usage: ./download-input.sh <day>
#
# Requires these variables, either in the environment or in a `.env` file
# next to this script:
#   AOC_SESSION  the value of the adventofcode.com `session` cookie
#   AOC_REPO     URL of this repo, sent in the User-Agent
#   AOC_EMAIL    contact email, sent in the User-Agent
set -euo pipefail

YEAR=2026
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]] || (( 10#$1 < 1 || 10#$1 > 25 )); then
    echo "usage: $0 <day (1-25)>" >&2
    exit 1
fi
day=$((10#$1))

if [[ -f "$ROOT/.env" ]]; then
    set -a
    # shellcheck disable=SC1090 # .env path is built at runtime and holds only config
    source "$ROOT/.env"
    set +a
fi

for var in AOC_SESSION AOC_REPO AOC_EMAIL; do
    if [[ -z "${!var:-}" ]]; then
        echo "error: $var is not set (add it to $ROOT/.env)" >&2
        exit 1
    fi
done

out="$ROOT/inputs/$(printf 'day_%02d.txt' "$day")"
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

# The cookie header is passed on stdin so the token doesn't show up in `ps`.
curl --fail --silent --show-error \
    --user-agent "$AOC_REPO by $AOC_EMAIL" \
    --header @- \
    --output "$tmp" \
    "https://adventofcode.com/$YEAR/day/$day/input" \
    <<<"Cookie: session=$AOC_SESSION"

mkdir -p "$ROOT/inputs"
mv "$tmp" "$out"
echo "Saved day $day input to ${out#"$ROOT"/}"
