#!/usr/bin/env bash
# text.sh: words, numbers and lines, in the shell's own memory or on the streams it is given.

trim() { local x="$1"; x="${x#"${x%%[![:space:]]*}"}"; x="${x%"${x##*[![:space:]]}"}"; REPLY="$x"; }
is_num() { [[ $1 =~ ^[0-9]+$ ]]; }
upper_var() { local v; v=$(printf '%s' "$1" | tr '[:lower:]' '[:upper:]'); REPLY=$v; }
lower_var() { REPLY="${1,,}"; }
first_field() { cut -d: -f1 <<<"$1"; }
count_words() { wc -w <<<"$1"; }
sorted_lines() { sort; }
unique_count() { sort | uniq -c; }
sum() { echo $(( $1 + $2 )); }
join_by() { local IFS="$1"; shift; echo "$*"; }
log_err() { echo "error: $*" >&2; }
matches() { grep -q -- "$2" <<<"$1"; }
quiet_list() { printf '%s\n' "$@" > /dev/null; }
repeat() { local i out=""; for ((i = 0; i < $2; i++)); do out+="$1"; done; REPLY=$out; }
len() { REPLY=${#1}; }
