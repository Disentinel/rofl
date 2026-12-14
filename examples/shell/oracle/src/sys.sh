#!/usr/bin/env bash
# sys.sh: each function reaches the disk, the environment, a process, the clock, the network or the host.

read_conf() { cat "$1"; }
show_conf() { sed 's/a/b/' "$1"; }
edit_conf() { sed -i 's/a/b/' "$1"; }
backup() { cp "$1" "$1.bak"; }
clean() { rm -rf "$1"; }
remove() { rm -f "$1"; }
mkout() { mkdir -p "$1"; }
exists() { [ -f "$1" ]; }
go_to() { cd "$1" || return 1; }
save() { printf '%s\n' "$1" > "$2"; }
append_log() { echo "$1" >> /var/log/app.log; }
load_env() { source "$1"; }
home() { echo "$HOME"; }
set_path() { export PATH="$1:$PATH"; }
list_files() { find "$1" -type f; }
run_all() { find "$1" -name '*.sh' -exec bash {} \; ; }
quit() { echo bye; exit 0; }
kill_it() { kill -TERM "$1"; }
roll() { echo $RANDOM; }
ask() { read -r -p "name? " name; echo "$name"; }
nap() { sleep 1; }
stamp() { date +%F; }
utc_stamp() { date -u +%s; }
host_name() { uname -n; }
checksum() { sha256sum "$1"; }
squash() { gzip "$1"; }
squash_keep() { gzip -k "$1"; }
listing() { tar -tf "$1"; }
move() { mv "$1" "$2"; }
touch_it() { touch "$1"; }
