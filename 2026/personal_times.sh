#!/bin/bash

# Fetches the personal leaderboard times and prints README lines like:
#   |   01 | 00:01:57 | 00:02:19 |       |
#
# Leaderboard times are measured from the puzzle unlock at 06:00 (local time).
# They are adjusted here to the time from the creation of the input file
# (inputs/dayNN.txt) to the correct answer, matching the README statement.
#
# Usage: ./personal_times.sh [saved-page.html]
# Without an argument the page is fetched with the session cookie from
# $HOME/.adventofcode.session. A saved page can be passed for offline runs.

set -e

YEAR=2026
LOCAL_UNLOCK_TIME="06:00"

if [ $# -ge 1 ]; then
    PAGE="$(cat "$1")"
else
    SESSION_FILE="$HOME/.adventofcode.session"
    if [ ! -f "$SESSION_FILE" ]; then
        echo "No session file found. Please create a file called .adventofcode.session in your home directory and put your session cookie in it." >&2
        exit 1
    fi
    SESSION="$(cat "$SESSION_FILE")"
    PAGE="$(curl -s "https://adventofcode.com/${YEAR}/leaderboard/self" -H "Cookie: session=$SESSION")"
fi

if ! grep -q '<pre>' <<<"$PAGE"; then
    echo "Could not find the personal times on the page. Check the session cookie." >&2
    exit 1
fi

# Adjust a leaderboard time (hh:mm:ss, >24h or -) by the time the input file
# was created after the puzzle unlock.
adjust() {
    local value="$1" file="$2" day="$3"

    case "$value" in
        -)
            printf '       '
            ;;
        '>24h')
            printf '    >24h'
            ;;
        *)
            local h m s seconds
            IFS=: read -r h m s <<<"$value"
            seconds=$((10#$h * 3600 + 10#$m * 60 + 10#$s))

            if [ -f "$file" ]; then
                local created unlock
                created="$(stat -c %Y "$file")"
                unlock="$(date -d "$(printf '%s-12-%02d %s' "$YEAR" "$day" "$LOCAL_UNLOCK_TIME")" +%s)"
                seconds=$((seconds - (created - unlock)))
            fi

            printf '%02d:%02d:%02d' $((seconds / 3600)) $((seconds % 3600 / 60)) $((seconds % 60))
            ;;
    esac
}

# Extract lines like "  1   00:27:44   01:01:44" from the <pre> block.
while read -r day p1 p2; do
    [ -z "$day" ] && continue

    pad_day="$(printf '%02d' "$day")"
    file="inputs/day${pad_day}.txt"

    if [ ! -f "$file" ]; then
        echo "warning: ${file} missing, using unadjusted leaderboard time for day ${day}" >&2
    fi

    printf '| %4s | %8s | %8s |       |\n' "$pad_day" "$(adjust "$p1" "$file" "$day")" "$(adjust "$p2" "$file" "$day")"
done < <(
    printf '%s\n' "$PAGE" \
        | sed -n '/<pre>/,/<\/pre>/p' \
        | sed -e 's/<[^>]*>//g' -e 's/&gt;/>/g' \
        | grep -E '^ *[0-9]+ ' | tac
)
