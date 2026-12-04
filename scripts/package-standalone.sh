#!/usr/bin/env bash
# Packs the three standalone binaries (orb, orb-play, OpenRB-338) built with
# `cargo build --release --target <target>` into a .zip (Windows) or .tar.gz (macOS/Linux),
# WITHOUT the VST3 plugin — the standalone-only package, for the standalone.yml workflow.
#
# The archive and its README.txt are branded "Reborn 338" (a rebranded fork of OpenRB-338 by
# pingw33n, with MIDI Clock sync and the Standard Mapping by Black Tie). The binary keeps its
# OpenRB-338 name internally (so the full-release scripts that reference it stay consistent);
# on macOS a Rebirth.app wrapper makes the Dock show "Reborn 338".
#
#   scripts/package-standalone.sh TARGET
#
# Strips the binaries (macOS/Linux; skipped on Windows where the runner has no `strip` for PE
# by default — the release profile is optimized already). Writes the folder
# Rebirth-<YYYY.MMDD.HHMM>-<target>/ with the binaries, LICENSE, README.txt and, on Linux,
# Rebirth.svg and Rebirth.desktop; archives it into dist/<target>/.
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
version=$(date -u -r "$SOURCE_DATE_EPOCH" "+%Y.%m%d.%H%M" 2>/dev/null || date -u -d "@$SOURCE_DATE_EPOCH" "+%Y.%m%d.%H%M")
# SUFFIX distinguishes the build profiles of the rolling release (ROADMAP §5.10):
# empty for the stable build, "-experimental" for the build with every flag on.
name=Rebirth-$version-$target${SUFFIX:-}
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

# macOS: a Rebirth.app wrapper so the Dock shows "Reborn 338" (CFBundleName). The executable inside
# is the OpenRB-338 binary (the bin name is unchanged, so the full-release scripts stay consistent).
if [ "$os" = macos ]; then
    app=$stage/Rebirth.app
    mkdir -p "$app/Contents/MacOS"
    cp "$bin_dir/OpenRB-338" "$app/Contents/MacOS/OpenRB-338"
    cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Reborn 338</string>
  <key>CFBundleDisplayName</key><string>Reborn 338</string>
  <key>CFBundleExecutable</key><string>OpenRB-338</string>
  <key>CFBundleIdentifier</key><string>io.blacktie.rebirth</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>10.13</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
fi

case "$os" in
    windows) run="Reborn 338 (OpenRB-338.exe, the app), orb.exe (the command line) and orb-play.exe (its player)" ;;
    macos)   run="Rebirth.app (the app), orb (the command line) and orb-play (its player)" ;;
    *) run="Reborn 338 (the app, the OpenRB-338 binary), orb (the command line) and orb-play (its player)" ;;
esac
cat > "$stage/README.txt" <<EOF
Reborn 338 $version ($target)

A rebranded fork of OpenRB-338 (by pingw33n) — a reimplementation of the audio engine of
Propellerhead ReBirth RB-338 2.01 — with MIDI Clock sync (master/slave) and the Standard Mapping
(MIDI control of the panel) added to the standalone app by Black Tie.

This package holds $run. It is the standalone-only build (no VST3 plugin).
None needs any file of the original program: the standard drum kit is built in.
Keep orb-play in the folder of orb: 'orb play' runs it from there.

EOF
case "$os" in
    windows) printf '%s\n' '  Reborn 338 (OpenRB-338.exe)            the desktop UI' \
                              '  orb render SONG.rbs -o SONG.flac   render a song to FLAC, Ogg Vorbis or WAV' \
                              '  orb --help                         all commands' \
                              '  orb-play SONG.rbs                  play a song (also: orb play SONG.rbs)' >> "$stage/README.txt" ;;
    macos) printf '%s\n' '  Rebirth.app                         the desktop UI (open it; the Dock shows Reborn 338)' \
                          '  orb render SONG.rbs -o SONG.flac    render a song to FLAC, Ogg Vorbis or WAV' \
                          '  orb --help                          all commands' \
                          '  orb-play SONG.rbs                   play a song (also: orb play SONG.rbs)' >> "$stage/README.txt" ;;
    *) printf '%s\n' '  Reborn 338 (OpenRB-338)                  the desktop UI' \
                     '  orb render SONG.rbs -o SONG.flac      render a song to FLAC, Ogg Vorbis or WAV' \
                     '  orb --help                           all commands' \
                     '  orb-play SONG.rbs                    play a song (also: orb play SONG.rbs)' >> "$stage/README.txt" ;;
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

To sync two Reborn 338 instances: A -> Options > Send MIDI Clock (creates a virtual out port on
macOS/Linux; on Windows use a loopback driver such as loopMIDI); B sets [midi] input_port to
A's port and Options > Sync to MIDI Clock.

The binaries are not signed. Licensed under GPL-3.0-only (see LICENSE).
Copyright (C) 2026 Black Tie. Based on OpenRB-338, Copyright (C) 2026 the OpenRB-338 authors.
MIDI Clock sync & Standard Mapping improvements (C) 2026 Black Tie.
EOF

case "$os" in
    linux)
        cp "$root/assets/ui/app_icon.svg" "$stage/Rebirth.svg"
        sed -e 's|@EXEC@|"@DIR@/OpenRB-338"|' -e 's|@ICON@|@DIR@/Rebirth.svg|' \
            "$root/scripts/OpenRB-338.desktop.in" > "$stage/Rebirth.desktop"
        ;;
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
