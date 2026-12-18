#!/bin/bash
# verify.sh — runs ../src/main.sh under bash and checks expected.rofl against what each variable and parameter held:
# a DEBUG trap inherited by functions and subshells (set -T) writes, before every command, what that command can see
# of the places expected.rofl names: in a function its positional parameters and the locals it has declared, at the
# top level the globals. `f()` is checked by the variable that captures it. Prints `ok` or each place that broke.
here=$(cd "$(dirname "$0")/.." && pwd)
exp="$here/expected.rofl"
log=$(mktemp)
pairs() { grep -o "$1(\"T[0-9]*\", \"[^\"]*\")" "$exp" | sed "s/$1(\"\(T[0-9]*\)\", \"\([^\"]*\)\")/\1 \2/" | grep -v '()$'; }
places=$(pairs reaches; pairs never)
export VERIFY_LOG="$log" VERIFY_PLACES="$(echo "$places" | cut -d' ' -f2 | sort -u)"
(
  cd "$here/src"
  declare -A VERIFY_DECLARED
  seen() {
    local fn="${FUNCNAME[1]}" p name v_ w_
    case "$fn" in source|main) fn="" ;; esac
    for p in $VERIFY_PLACES; do
      case "$p" in
        *.*) [ "${p%%.*}" = "$fn" ] || continue; name="${p#*.}" ;;
        *) [ -z "$fn" ] || continue; name="$p" ;;
      esac
      case "$name" in
        \$[0-9]) i="${name#\$}"; v_="${!i}" ;;
        *\[\]) [ "$fn" ] && [ -z "${VERIFY_DECLARED[$fn.$name]}" ] && continue; n_="${name%\[\]}"; v_=$(eval "printf '%s\n' \"\${${n_}[@]}\"") ;;
        *) [ "$fn" ] && [ -z "${VERIFY_DECLARED[$fn.$name]}" ] && continue; v_="${!name}" ;;
      esac
      for w_ in $v_; do echo "$p=$w_" >> "$VERIFY_LOG"; done
    done
    case "$VERIFY_CMD" in local\ *) name="${VERIFY_CMD#local }"; VERIFY_DECLARED[$fn.${name%%=*}]=1 ;; esac
  }
  set -T
  trap 'VERIFY_CMD="$BASH_COMMAND" seen "$@"' DEBUG
  . ./main.sh
  :
) > /dev/null 2>&1
bad=0
while read -r t p; do grep -qxF "$p=$t" "$log" || { echo "missed $t at $p"; bad=1; }; done < <(pairs reaches)
while read -r t p; do grep -qxF "$p=$t" "$log" && { echo "never broken: $t at $p"; bad=1; }; done < <(pairs never)
rm -f "$log"
[ $bad = 0 ] && echo ok
exit $bad
