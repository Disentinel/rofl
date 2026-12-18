# lib.sh — sourced by main.sh: a global and functions the script shares with it
LIB_NAME=T6

echo_back() {
  echo "$1"
}

second_of() {
  local first="$1"
  shift
  local second="$1"
  echo "$second"
}
