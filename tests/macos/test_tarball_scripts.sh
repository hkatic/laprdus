#!/bin/bash
#
# Tests of the install and removal scripts of the macOS tarball
# (installers/macos/tarball), in a temporary folder:
#
#   tests/macos/test_tarball_scripts.sh
#
# The installed uninstall.sh removes the installation it belongs to, also one
# under a prefix of the user's own (until 2026-12-24 it looked in /usr/local
# and left that one where it was). Nothing outside the temporary folder is
# read or changed: the copy in the tarball, whose default is /usr/local, is
# always given a prefix here. Runs on other systems too, with cp for ditto.

set -euo pipefail

SCRIPTS="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../installers/macos/tarball" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT
FAILED=0

check() {
    if [ "$2" = "$3" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1: ${2:-nothing}, not ${3:-nothing}"
        FAILED=1
    fi
}

# What is installed under a prefix.
files() { (cd "$1" && find . -type f | sort | tr '\n' ' '); }

if ! command -v ditto >/dev/null 2>&1; then
    mkdir "${WORK}/tools"
    printf '#!/bin/bash\n# ditto -v FROM TO\nif [ -d "$2" ]; then mkdir -p "$3" && cp -R "$2/." "$3"; else cp "$2" "$3"; fi\n' \
        >"${WORK}/tools/ditto"
    chmod +x "${WORK}/tools/ditto"
    PATH="${WORK}/tools:${PATH}"
fi

TARBALL="${WORK}/laprdus-0.0.0-macos-universal"
mkdir -p "${TARBALL}/bin" "${TARBALL}/lib" "${TARBALL}/include/laprdus" "${TARBALL}/share/laprdus" \
    "${TARBALL}/share/doc/laprdus"
for file in bin/laprdus lib/liblaprdus.dylib include/laprdus/laprdus_api.h share/laprdus/Josip.bin \
    share/doc/laprdus/README; do
    echo test >"${TARBALL}/${file}"
done
cp "${SCRIPTS}/install.sh" "${SCRIPTS}/uninstall.sh" "${TARBALL}/"

INSTALLED="./bin/laprdus ./include/laprdus/laprdus_api.h ./lib/liblaprdus.dylib ./share/doc/laprdus/README"
INSTALLED="${INSTALLED} ./share/laprdus/Josip.bin ./share/laprdus/uninstall.sh "
# A space in the prefix, and a file of another program under it
for prefix in "${WORK}/my programs" "${WORK}/second" "${WORK}/third"; do
    mkdir -p "${prefix}/share/other"
    echo other >"${prefix}/share/other/file"
    bash "${TARBALL}/install.sh" "${prefix}" >/dev/null
    check "installed under ${prefix##*/}" "$(files "${prefix}")" \
        "$(printf '%s\n' ${INSTALLED} ./share/other/file | sort | tr '\n' ' ')"
done

bash "${WORK}/my programs/share/laprdus/uninstall.sh" >/dev/null
check "the installed script removes its own installation" "$(files "${WORK}/my programs")" "./share/other/file "
check "and no other" "$(files "${WORK}/second" | wc -w | tr -d ' ')" 7

(cd "${WORK}/second/share/laprdus" && bash ./uninstall.sh >/dev/null)
check "also when it is started in its folder" "$(files "${WORK}/second")" "./share/other/file "

bash "${TARBALL}/uninstall.sh" "${WORK}/third" >/dev/null
check "the tarball's copy removes the prefix it is given" "$(files "${WORK}/third")" "./share/other/file "

bash "${TARBALL}/install.sh" "${WORK}/second" >/dev/null
bash "${TARBALL}/install.sh" "${WORK}/third" >/dev/null
bash "${WORK}/second/share/laprdus/uninstall.sh" "${WORK}/third" >/dev/null
check "a prefix given to the installed script comes first" "$(files "${WORK}/third")" "./share/other/file "
check "and its own installation stays" "$(files "${WORK}/second" | wc -w | tr -d ' ')" 7

exit "${FAILED}"
