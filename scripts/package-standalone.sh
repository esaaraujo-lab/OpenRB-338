#!/usr/bin/env bash
# Packs the three standalone binaries (orb, orb-play, OpenRB-338) built with
# `cargo build --release --target <target>` into a .zip (Windows) or .tar.gz (macOS/Linux),
# WITHOUT the VST3 plugin — the standalone-only package (docs/building.md), for the
# standalone.yml workflow. Reads the binaries from target/<target>/${PROFILE:-release}/.
#
#   scripts/package-standalone.sh TARGET
#
# Strips the binaries (macOS/Linux; skipped on Windows where the runner has no `strip` for PE
# by default — the release profile is optimized already). Writes the folder
# OpenRB-338-<YYYY.MMDD.HHMM>-<target>/ with the binaries, LICENSE, README.txt and, on
# non-Windows, OpenRB-338.svg and OpenRB-338.desktop; archives it into dist/<target>/.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
target=${1:?usage: scripts/package-standalone.sh TARGET}
dist=${DIST:-$root/dist}
profile=${PROFILE:-release}

case "$target" in
    *-pc-windows-*) os=windows; exe=.exe ;;
    *-apple-darwin) os=macos; exe= ;;
    *-unknown-linux-*) os=linux; exe= ;;
    *) echo "unknown target: $target" >&2; exit 2 ;;
esac

export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(date +%s)}
version=$(date -u -r "$SOURCE_DATE_EPOCH" "+%Y.%m%d.%HMM" 2>/dev/null || date -u -d "@$SOURCE_DATE_EPOCH" "+%Y.%m%d.%HMM")
name=OpenRB-338-$version-$target
bin_dir=$root/target/$target/$profile

for b in orb orb-play OpenRB-338; do
    [ -f "$bin_dir/$b$exe" ] || { echo "missing $bin_dir/$b$exe (build first: cargo build --$profile --target $target --bin orb --bin orb-play --bin OpenRB-338)" >&2; exit 1; }
done

stage=$dist/$target/stage/$name
rm -rf "$dist/$target/stage"
mkdir -p "$stage"
for b in orb orb-play OpenRB-338; do
    cp "$bin_dir/$b$exe" "$stage/$b$exe"
    [ "$os" = windows ] || strip "$stage/$b$exe" 2>/dev/null || true
done
cp "$root/LICENSE" "$stage/LICENSE"

case "$os" in
    windows) run="OpenRB-338.exe (the app), orb.exe (the command line) and orb-play.exe (its player)" ;;
    *) run="OpenRB-338 (the app), orb (the command line) and orb-play (its player)" ;;
esac
cat > "$stage/README.txt" <<EOF
OpenRB-338 $version ($target)

A reimplementation of the audio engine of Propellerhead ReBirth RB-338 2.01, with MIDI Clock
sync (master/slave) and the Standard Mapping (MIDI control of the panel) in the standalone app.

This package holds $run. It is the standalone-only build (no VST3 plugin).
None needs any file of the original program: the standard drum kit is built in.
Keep orb-play in the folder of orb: 'orb play' runs it from there.

EOF
case "$os" in
    windows) printf '%s\n' '  OpenRB-338.exe                    the desktop UI' \
                              '  orb render SONG.rbs -o SONG.flac  render a song to FLAC, Ogg Vorbis or WAV' \
                              '  orb --help                        all commands' \
                              '  orb-play SONG.rbs                 play a song (also: orb play SONG.rbs)' >> "$stage/README.txt" ;;
    *) printf '%s\n' '  OpenRB-338                          the desktop UI' \
                     '  orb render SONG.rbs -o SONG.flac    render a song to FLAC, Ogg Vorbis or WAV' \
                     '  orb --help                          all commands' \
                     '  orb-play SONG.rbs                   play a song (also: orb play SONG.rbs)' >> "$stage/README.txt" ;;
esac
cat >> "$stage/README.txt" <<'EOF'

MIDI (Options menu, or the [midi] table of OpenRB-338.toml / OpenRB-338.portable)
----------------------------------------------------------------------
Sync to MIDI Clock   the engine follows an external MIDI Clock (slave): the tempo locks and
                     the Sync LED lights. Other instances / hardware follow this one with
                     Send MIDI Clock.
Remote MIDI Control  the Standard Mapping is on: CC 7-127 and notes move the panel
                     (see docs/standard_midi_mapping.md).
Send MIDI Clock      the app is a MIDI Clock master: it emits 0xF8 pulses and Start/Stop so
                     other instances follow this one's tempo.

To sync two instances: A -> Options > Send MIDI Clock (creates a virtual out port on macOS/Linux;
on Windows use a loopback driver such as loopMIDI); B sets [midi] input_port to A's port and
Options > Sync to MIDI Clock.

The binaries are not signed. Licensed under GPL-3.0-only (see LICENSE).
EOF

case "$os" in
    linux)
        cp "$root/assets/ui/app_icon.svg" "$stage/OpenRB-338.svg"
        sed -e 's|@EXEC@|"@DIR@/OpenRB-338"|' -e 's|@ICON@|@DIR@/OpenRB-338.svg|' \
            "$root/scripts/OpenRB-338.desktop.in" > "$stage/OpenRB-338.desktop"
        ;;
    macos) ;; # the .app bundle is the macOS release path; this tarball holds the raw binaries
esac

mkdir -p "$dist/$target"
case "$os" in
    windows)
        (cd "$dist/$target/stage" && 7z a -tzip "$dist/$target/$name.zip" "$name" >/dev/null)
        out=$dist/$target/$name.zip
        ;;
    *)
        tar -C "$dist/$target/stage" -czf "$dist/$target/$name.tar.gz" "$name"
        out=$dist/$target/$name.tar.gz
        ;;
esac
rm -rf "$dist/$target/stage"
echo "packaged: $out"
