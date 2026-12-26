#!/bin/bash
set -euo pipefail

version=1.7.12
case "$(uname -m)" in
  arm64)
    arch=arm64
    checksum=aba9ced2dee8d27fecca3dc7feb1a7f9a52caefa1eb46f3271ea66b6e0e6953f ;;
  x86_64)
    arch=amd64
    checksum=5b44c3bc2255115c9b69e30efc0fecdf498fdb63c5d58e17084fd5f16324c644 ;;
  *) echo "Unsupported Mac architecture" >&2; exit 1 ;;
esac

mkdir -p target/tools
cd target/tools
file="actionlint_${version}_darwin_${arch}.tar.gz"
if [[ ! -f "$file" ]]; then
  curl -fsSL --retry 3 "https://github.com/rhysd/actionlint/releases/download/v$version/$file" -o "$file.part"
  mv "$file.part" "$file"
fi
printf '%s  %s\n' "$checksum" "$file" | shasum -a 256 -c -
tar -xzf "$file" actionlint
