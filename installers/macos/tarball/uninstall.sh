#!/bin/bash
#
# LaprdusTTS command-line tools for macOS: removal script
#
# Removes what install.sh put under the prefix. The installed copy,
# <prefix>/share/laprdus/uninstall.sh, removes the installation it belongs
# to (until 2026-12-24 always the one in /usr/local); the copy in the
# tarball removes /usr/local's. A prefix given to either comes first.
# Usage: sudo ./uninstall.sh [prefix]
#
set -e

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
case "${HERE}" in
    */share/laprdus) PREFIX="${1:-${HERE%/share/laprdus}}" ;;
    *) PREFIX="${1:-/usr/local}" ;;
esac

echo "Removing LaprdusTTS from ${PREFIX}..."
rm -fv "${PREFIX}/bin/laprdus" "${PREFIX}/lib/liblaprdus.dylib"
rm -rfv "${PREFIX}/include/laprdus" "${PREFIX}/share/doc/laprdus"
# The uninstall script itself lives in share/laprdus; the directory goes last.
rm -rfv "${PREFIX}/share/laprdus"
echo "Done."
