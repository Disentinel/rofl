#!/bin/bash
# main.sh — where each tagged word goes; examples/shell/flow/expected.rofl says it, verify/verify.sh checks it under bash
. ./lib.sh

# assignment: a copy, quoted or not; a word built around a value is another value
a=T1
b="$a"
c=$a
d="pre$a"

# arguments into positional parameters; locals of the function
greet() {
  local who="$1"
  local what=$2
  msg="$what"
}
greet T2 "$b"

# what a function echoes is the value of its command substitution
r=$(echo_back T3)
e=$(echo "$c")

# shift moves $2 to $1
s=$(second_of T4 T5)

# "$@" hands every positional parameter on
fwd() {
  echo_back "$@"
}
f=$(fwd T7)

# a global of the sourced file
n="$LIB_NAME"

# a local hides the global of its name
x=T8
shadow() {
  local x=T9
  y="$x"
}
shadow

# a function sees the locals of the function that called it
outer() {
  local z=T10
  inner
}
inner() {
  seen="$z"
}
outer

# read from a here-string
read -r h <<< "T11"
w=T12
read -r h2 <<< "$w"

# a pipe into while read
echo T13 | while read -r line; do last="$line"; done

# a process substitution into while read
while read -r item; do got="$item"; done < <(echo_back T14)

# arrays: put, append, every element, one element
arr=(T15 T16)
arr+=(T17)
for el in "${arr[@]}"; do picked="$el"; done
one="${arr[1]}"

# for over words
for k in T18 T19; do key="$k"; done

# a default where the variable is empty
dflt="${unset_var:-T20}"

# export, declare
export EXP=T21
copy="$EXP"
declare -r ro=T22
ro2="$ro"

# printf -v writes its variable
printf -v pv '%s' "$a"

# a value sent to a file is not the function's
quiet() {
  echo T23 > /dev/null
  echo T24
}
q=$(quiet)
