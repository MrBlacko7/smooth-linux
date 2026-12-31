#!/bin/sh
# Build a .deb from a release build. Run from the repo root after
# `cargo build --release`. Output: smooth_<version>_amd64.deb
set -e
VERSION=$(grep -m1 '^version' crates/linux/Cargo.toml | sed 's/.*"\(.*\)".*/\1/')
if [ ! -f target/release/smooth ]; then
    echo "target/release/smooth not found — run 'cargo build --release' first" >&2
    exit 1
fi
STAGE=$(mktemp -d)
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/doc/smooth"
cp target/release/smooth "$STAGE/usr/bin/smooth"
chmod 755 "$STAGE/usr/bin/smooth"
cp LICENSE "$STAGE/usr/share/doc/smooth/copyright"
cp README.md NOTICE.md "$STAGE/usr/share/doc/smooth/" 2>/dev/null || true
cat > "$STAGE/DEBIAN/control" <<EOF
Package: smooth
Version: $VERSION
Section: utils
Priority: optional
Architecture: amd64
Depends: libgtk-4-1
Maintainer: mrblack07 <mrblack07@users.noreply.github.com>
Description: Smooth shell for Linux — port of fursonek/smooth
 A floating bar of glass islands and one pill that grows into whatever
 you need, for Linux desktops (GNOME/KDE, Wayland/X11).
 Early port: the config engine and platform layer are done; the shell UI
 is in progress. See /usr/share/doc/smooth/README.md.
EOF
dpkg-deb --build --root-owner-group "$STAGE" "smooth_${VERSION}_amd64.deb"
rm -rf "$STAGE"
echo "built: smooth_${VERSION}_amd64.deb"