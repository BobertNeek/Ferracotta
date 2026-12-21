#!/usr/bin/env bash
# Build from the tested native archive on a matching Ubuntu or Debian host.
# Usage: bash scripts/debian.sh target/packages/Ferracotta-Linux-x86_64.tar.gz
set -euo pipefail

archive=$(realpath "${1:?Pass a Ferracotta Linux .tar.gz archive}")
case "$(dpkg --print-architecture)" in
  amd64) platform=x86_64 ;;
  arm64) platform=aarch64 ;;
  *) echo "Expected amd64 or arm64" >&2; exit 1 ;;
esac
[[ $(basename "$archive") == "Ferracotta-Linux-$platform.tar.gz" ]]
dest="${archive%.tar.gz}.deb"
[[ ! -e "$dest" ]] || { echo "$dest already exists" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
tar -xzf "$archive" --no-same-owner
version=$(Ferracotta/ferracotta --version)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
arch=$(dpkg --print-architecture)
maintainer="Ferracotta contributors <227114053+BobertNeek@users.noreply.github.com>"
doc=stage/usr/share/doc/ferracotta
mkdir -p stage/DEBIAN stage/usr/{bin,share/applications,share/pixmaps} "$doc" debian
for name in ferracotta ferracotta-studio; do
  install -m755 "Ferracotta/$name" stage/usr/bin/
done
cp -R Ferracotta/{CLI.md,skills,Licenses,cinders.fedit,kilnivore.png,tidepool,creatures} "$doc/"
cp Ferracotta/ferracotta.png stage/usr/share/pixmaps/ferracotta.png
cat Ferracotta/Licenses/{LICENSE-MIT,LICENSE-APACHE,FiraSans-License.txt} > "$doc/copyright"
sed -e 's,Open a terminal in this folder and run ./ferracotta-studio.,Open Ferracotta Studio from your applications menu.,' \
    -e 's,\./ferracotta --template,ferracotta --template,' \
    'Ferracotta/Start here.txt' > "$doc/README"
cat > stage/usr/share/applications/io.github.BobertNeek.Ferracotta.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Ferracotta Studio
GenericName=3D Creature Creator
Comment=Sculpt, paint, and animate 3D creatures, then export them to Blender, glTF, or Bevy
Exec=ferracotta-studio %f
Icon=ferracotta
Terminal=false
Categories=Graphics;3DGraphics;
Keywords=character;creature;creator;spore;sculpt;animation;Bevy;Rust;glTF;Blender;
EOF

# Read the minimum shared library versions from both ELF binaries.
cat > debian/control <<EOF
Source: ferracotta
Section: graphics
Priority: optional
Maintainer: $maintainer

Package: ferracotta
Architecture: any
Description: Spore-style 3D creature creator and CLI for Rust & Bevy
EOF
deps=$(dpkg-shlibdeps -O stage/usr/bin/ferracotta stage/usr/bin/ferracotta-studio | sed -n 's/^shlibs:Depends=//p')
[[ $deps == *libc6* ]]
cat > stage/DEBIAN/control <<EOF
Package: ferracotta
Version: $version
Section: graphics
Priority: optional
Architecture: $arch
Maintainer: $maintainer
Installed-Size: $(du -sk stage/usr | cut -f1)
Depends: $deps, libvulkan1, libx11-6, libxkbcommon0, libxkbcommon-x11-0, libxcursor1, libxi6, libxrandr2, libwayland-client0
Recommends: xdg-desktop-portal
Suggests: blender
Homepage: https://github.com/BobertNeek/Ferracotta
Description: Spore-style 3D creature creator and CLI for Rust & Bevy
 Sculpt smooth-min SDF bodies from a spine and reusable parts, paint coats
 with fur shells, test-drive IK animations, save editable PNG cards, or
 export rigged glTF/GLB and Blender files.
EOF

dpkg-deb --root-owner-group -Zxz -z3 --build stage "$dest"
dpkg-deb --info "$dest"
dpkg-deb --extract "$dest" check
cmp Ferracotta/ferracotta check/usr/bin/ferracotta
cmp Ferracotta/ferracotta-studio check/usr/bin/ferracotta-studio
diff -r Ferracotta/skills check/usr/share/doc/ferracotta/skills
desktop-file-validate check/usr/share/applications/io.github.BobertNeek.Ferracotta.desktop
check/usr/bin/ferracotta check/usr/share/doc/ferracotta/kilnivore.png --inspect > /dev/null
check/usr/bin/ferracotta-studio check/usr/share/doc/ferracotta/tidepool/starter.png --inspect > /dev/null
