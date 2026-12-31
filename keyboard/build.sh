#!/bin/bash
# Builds and installs the Chinese keyboard program. Run it on the phone as root. DEST=/some/dir ./build.sh puts everything there instead, for a try.
# The words come from rime-ice (GPL-3.0). Its scripts (Lua) are not used and not installed.
set -e
here=$(cd "$(dirname "$0")" && pwd); lib=${DEST:-/usr/local}/lib; share=${DEST:-/usr/local}/share/flip5-rime
apt-get install -y --no-install-recommends git g++ librime-dev librime-bin libimecore-dev libimepinyin-dev libime-data
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
git clone -q https://github.com/iDvel/rime-ice "$w/ice"; git -C "$w/ice" checkout -q 1b6b7d8 2>/dev/null || true      # the state that was tested
cp "$here"/*.schema.yaml "$w/ice/"; mkdir "$w/user"
printf 'patch:\n  schema_list:\n    - schema: p26f\n    - schema: t9f\n' > "$w/user/default.custom.yaml"
echo 'preparing the words, about a minute'; rime_deployer --build "$w/user" "$w/ice" "$w/user/build" > "$w/log" 2>&1 || { tail "$w/log"; exit 1; }
rm -rf "$share"; mkdir -p "$share/build" "$lib"
cp "$w"/user/build/{default.yaml,p26f.*,t9f.*,rime_ice.*} "$share/build/"; cp "$w/ice/LICENSE" "$share/LICENSE.rime-ice"
g++ -O2 -std=c++17 -DRD="\"$share\"" "$here/flip5-pinyin.cpp" -o "$lib/flip5-pinyin" -I/usr/include/LibIME -I/usr/include/Fcitx5/Utils -lIMEPinyin -lIMECore -lFcitx5Utils -lboost_iostreams -lrime
printf 'x\nk n:0\nk i:0\nk h:0\nk a:0\nk o:0\n' | "$lib/flip5-pinyin" "$w/try" | tail -1 | grep -q '你好' && echo 'works'
