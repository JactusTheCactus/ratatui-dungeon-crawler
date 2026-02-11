#!/usr/bin/env bash
set -uo pipefail
clean=
mode=
build=debug
for i in "$@"; do
	case "$i" in
		c|clean)clean=0;;
		re|release)
			mode=--$i
			build=release
		;;
	esac
done
rm -rf bin
mkdir -p bin/{debug,release}
if [[ -n $clean ]]
	then cargo clean
fi
cargo check
cargo +nightly fmt
cargo clippy
cargo build $mode
cp target/$build/ratatui-dungeon-crawler bin/$build/game
find . ! '(' -path './target/*' -o -path './.git/*' ')' -empty -delete
"./bin/$build/game"
