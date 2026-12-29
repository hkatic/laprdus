#!/bin/bash
#
# Tests of the scripts that install and remove Laprdus on Linux, in a temporary
# folder and without root:
#
#   tests/linux/test_install_scripts.sh
#
#  - the tarball's install.sh and uninstall.sh (ISSUES.md I-297);
#  - the block that every package writes into Speech Dispatcher's speechd.conf
#    and takes out of it again (ISSUES.md I-314).
#
# The scripts are run as copies whose /usr and /etc are folders of the test,
# with stand-ins for the commands that reach the running system, and with a
# PATH that holds nothing but these and the few tools they need. So nothing
# outside the temporary folder is read or changed. installers/linux/ci/test.sh
# runs this in the container of every distribution.

set -euo pipefail
export LC_ALL=C # the order of the files

INSTALLERS="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../installers/linux" && pwd)"
WORK="$(mktemp -d)"
FAILED=0
RUNNING=
trap '[ -z "${RUNNING}" ] || kill "${RUNNING}" 2>/dev/null; rm -rf "${WORK}"' EXIT

check() {
    if [ "$2" = "$3" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1:"
        printf '%s\n' "${2:-nothing}" | sed 's/^/       is:        /'
        printf '%s\n' "${3:-nothing}" | sed 's/^/       should be: /'
        FAILED=1
    fi
}

# Whether text $1 contains $2.
has() { if [[ "$1" == *"$2"* ]]; then echo yes; else echo no; fi; }

# --- The system of the test --------------------------------------------------

SYS="${WORK}/system"
CONF="${SYS}/etc/speech-dispatcher/speechd.conf"
MODULES="${SYS}/usr/lib/speech-dispatcher-modules"
TOOLS="${WORK}/tools"
mkdir -p "${TOOLS}"
for tool in awk bash cat chmod cp dirname grep ln ls mkdir realpath rm sed uname; do
    if path="$(command -v "${tool}")"; then ln -s "${path}" "${TOOLS}/${tool}"; fi
done
for tool in systemctl loginctl killall; do
    printf '#!/bin/bash\necho "%s $*" >>"%s/calls"\n' "${tool}" "${WORK}" >"${TOOLS}/${tool}"
    chmod +x "${TOOLS}/${tool}"
done

# A new system with Speech Dispatcher and the speechd.conf $1.
system() {
    rm -rf "${SYS}" "${WORK}/calls"
    mkdir -p "${MODULES}" "${SYS}/usr/sbin" "${SYS}/etc/speech-dispatcher/modules" "${SYS}/etc/ld.so.conf.d"
    printf '#!/bin/bash\n' >"${MODULES}/sd_dummy"
    # Where Debian has it: not in the PATH of the test
    printf '#!/bin/bash\necho ldconfig >>"%s/calls"\n' "${WORK}" >"${SYS}/usr/sbin/ldconfig"
    chmod +x "${MODULES}/sd_dummy" "${SYS}/usr/sbin/ldconfig"
    printf '%s\n' "$1" >"${CONF}"
}

# Copies script $1 to $2 for the system of the test, run by the user $3 (0 is
# root; for another, no folder of the system may be written).
adapt() {
    sed -e "s#/usr#${SYS}/usr#g; s#/etc/#${SYS}/etc/#g; s#:/sbin#:${SYS}/sbin#g; s/\\\$EUID/$3/g" "$1" >"$2"
    [ "$3" -eq 0 ] || sed -i 's/\[ -w [^]]* \]/false/g' "$2"
    chmod +x "$2"
}

# Runs a command with the tools of the test; what it says and its exit code.
run() {
    local code=0
    (export PATH="${TOOLS}" HOME="${WORK}/home"; "$@") >"${WORK}/said" 2>&1 || code=$?
    [ "${code}" -eq 0 ] || echo "exit ${code}" >>"${WORK}/said"
    cat "${WORK}/said"
}

calls() { cat "${WORK}/calls" 2>/dev/null || true; }

# --- The tarball ---------------------------------------------------------------

TARBALL="${WORK}/home/Downloads/laprdus-0.0.0-linux-x86_64"

# The unpacked tarball of version $1, for the user $2.
tarball() {
    rm -rf "${TARBALL}"
    mkdir -p "${TARBALL}"/{bin,lib/speech-dispatcher-modules,include/laprdus,share/laprdus,share/doc/laprdus} \
        "${TARBALL}/etc/speech-dispatcher/modules"
    local file
    for file in bin/laprdus lib/liblaprdus.so lib/speech-dispatcher-modules/sd_laprdus include/laprdus/laprdus_api.h \
        share/laprdus/Josip.bin share/doc/laprdus/README etc/speech-dispatcher/modules/laprdus.conf; do
        echo "$1" >"${TARBALL}/${file}"
    done
    adapt "${INSTALLERS}/tarball/install.sh" "${TARBALL}/install.sh" "$2"
    adapt "${INSTALLERS}/tarball/uninstall.sh" "${TARBALL}/uninstall.sh" "$2"
}

# What is installed under a prefix. (Not every distribution's container has
# "find".)
files() {
    (
        shopt -s globstar dotglob nullglob
        cd "$1"
        for file in **; do if [ ! -d "${file}" ]; then printf './%s ' "${file}"; fi; done
    )
}

INSTALLED="./bin/laprdus ./include/laprdus/laprdus_api.h ./lib/liblaprdus.so ./share/doc/laprdus/README"
INSTALLED="${INSTALLED} ./share/laprdus/Josip.bin ./share/laprdus/uninstall.sh "
USR_LOCAL="${SYS}/usr/local"

system 'LogLevel 3'
tarball first 0
cd "${TARBALL}"
said="$(run ./install.sh)"
check "the tarball is installed under /usr/local" "$(files "${USR_LOCAL}")" "${INSTALLED}"
check "to its end, ldconfig not being in the PATH" "$(has "${said}" "uninstall.sh") $(has "${said}" "exit ")" "yes no"
check "the linker's cache is made anew, Speech Dispatcher restarted" \
    "$(calls | grep -c '^ldconfig$') $(calls | grep -c '^systemctl try-restart speech-dispatcher$')" "1 1"
check "Speech Dispatcher is configured, and it says so" \
    "$(grep -c '^# BEGIN LAPRDUS TTS' "${CONF}") $(has "${said}" "has been configured and restarted")" "1 yes"

# An update while a screen reader speaks with the module: the file of a running
# program cannot be written into. The program is a copy of bash, which runs under
# any name: "sleep" is one program with all of coreutils on Ubuntu 26.04, and that
# one ends at a name it does not know.
cp --remove-destination "$(realpath "${BASH}")" "${MODULES}/sd_laprdus"
chmod +x "${MODULES}/sd_laprdus"
mkfifo "${WORK}/quiet"
"${MODULES}/sd_laprdus" -c 'read -r -t 60 _ <>"$1"' _ "${WORK}/quiet" &
RUNNING=$!
check "(the module runs, and cannot be written into)" \
    "$(sleep 0.5; kill -0 "${RUNNING}" && ! : 2>/dev/null >>"${MODULES}/sd_laprdus" && echo yes)" yes
touch "${USR_LOCAL}/share/laprdus/Vlado.bin" "${USR_LOCAL}/include/laprdus/types.hpp" # as version 1.0 had
tarball second 0
cd "${TARBALL}"
said="$(run ./install.sh)"
check "an update while the module runs" \
    "$(grep -lx second "${MODULES}/sd_laprdus" "${USR_LOCAL}/share/laprdus/Josip.bin")" "${MODULES}/sd_laprdus
${USR_LOCAL}/share/laprdus/Josip.bin"
check "which it lets run" "$(kill -0 "${RUNNING}" && echo yes)" yes
check "and nothing of version 1.0 stays" "$(files "${USR_LOCAL}")" "${INSTALLED}"
kill "${RUNNING}"
RUNNING=

run "${USR_LOCAL}/share/laprdus/uninstall.sh" >/dev/null
check "the installed script removes it all" "$(files "${USR_LOCAL}") $(ls "${MODULES}") $(cat "${CONF}")" \
    " sd_dummy LogLevel 3"

# Started from another folder
system 'LogLevel 3'
mkdir -p "${WORK}/home/bin"
echo mine >"${WORK}/home/bin/my-own-script"
cd "${WORK}/home"
run Downloads/laprdus-0.0.0-linux-x86_64/install.sh >/dev/null
check "started from another folder it installs what is beside it" "$(files "${USR_LOCAL}")" "${INSTALLED}"
said="$(run Downloads/laprdus-0.0.0-linux-x86_64/install.sh programs/laprdus/)"
check "and a prefix is one of that folder" "$(files "${WORK}/home/programs/laprdus")" \
    "${INSTALLED/ .\/share\/doc/ ./lib/speech-dispatcher-modules/sd_laprdus ./share/doc}"
check "written out in what it says" "$(has "${said}" "  ${WORK}/home/programs/laprdus/bin/laprdus \"Dobar dan!\"")" yes

# Another prefix: the module finds the voices above the folder it is in
check "the module is beside the voices of the prefix, with a link to it" "$(realpath "${MODULES}/sd_laprdus")" \
    "$(realpath "${WORK}/home/programs/laprdus")/lib/speech-dispatcher-modules/sd_laprdus"
run "${WORK}/home/programs/laprdus/share/laprdus/uninstall.sh" >/dev/null
check "both are removed" "$(files "${WORK}/home/programs/laprdus")$(ls "${MODULES}")" "sd_dummy"
ln -s "${WORK}/home/bin/my-own-script" "${MODULES}/sd_laprdus"
run "${TARBALL}/install.sh" >/dev/null
check "a link in the module's place is replaced, not followed" \
    "$(cat "${MODULES}/sd_laprdus" "${WORK}/home/bin/my-own-script" | tr '\n' ' ')" "second mine "
rm "${MODULES}/sd_laprdus"
run "${TARBALL}/install.sh" "${SYS}/usr/" >/dev/null
check "under /usr it needs no link" "$(cat "${MODULES}/sd_laprdus") $(realpath "${MODULES}/sd_laprdus")" \
    "second $(realpath "${MODULES}")/sd_laprdus"

# Without root
system 'LogLevel 3'
tarball second 1000
said="$(run "${TARBALL}/install.sh" "${WORK}/home/.local")"
check "a user's own installation" "$(files "${WORK}/home/.local")" "${INSTALLED}"
check "has no module, and it says so" \
    "$(has "${said}" "was not installed") $(has "${said}" "has been configured")" "yes no"
check "it changes and restarts nothing of the system's" \
    "$(cat "${CONF}") $(ls "${MODULES}") $(calls)" "LogLevel 3 sd_dummy "
check "it is removed without sudo" \
    "$(has "${said}" "  ${WORK}/home/.local/share/laprdus/uninstall.sh") $(has "${said}" "  sudo ")" "yes no"
# (also beside a package, whose module and settings of the system stay)
printf '# BEGIN LAPRDUS TTS\n%s\n# END LAPRDUS TTS\n' 'LanguageDefaultModule "sl" "laprdus"' >"${CONF}"
echo package >"${MODULES}/sd_laprdus"
said="$(run "${WORK}/home/.local/share/laprdus/uninstall.sh")"
check "and so it is" "$(files "${WORK}/home/.local")$(has "${said}" "exit ")" "no"
check "beside a package, which stays" "$(grep -c LAPRDUS "${CONF}") $(cat "${MODULES}/sd_laprdus")" "2 package"

# Root without Speech Dispatcher, and a word that is no prefix
system 'LogLevel 3'
rm -r "${SYS}/usr/lib" "${SYS}/etc/speech-dispatcher"
tarball second 0
said="$(run "${TARBALL}/install.sh")"
check "without Speech Dispatcher it is installed too" "$(files "${USR_LOCAL}")" "${INSTALLED}"
check "and says what is missing" \
    "$(has "${said}" "Speech Dispatcher was not found") $(has "${said}" "has been configured")" "yes no"
for option in --help --prefix=/usr; do
    said="$(cd "${WORK}/home" && run "${TARBALL}/install.sh" "${option}")"
    check "${option} is no prefix" "$(has "${said}" "Usage: ") $(ls "${WORK}/home" | tr '\n' ' ')" \
        "yes Downloads bin programs "
    for script in "${TARBALL}/uninstall.sh" "${USR_LOCAL}/share/laprdus/uninstall.sh"; do
        said="$(cd "${WORK}/home" && run "${script}" "${option}")"
        check "and removes nothing" "$(has "${said}" "Usage: ") $(files "${USR_LOCAL}")" "yes ${INSTALLED}"
    done
done
cd "${WORK}"

# --- The block in speechd.conf ----------------------------------------------------

scriptlet() { sed -n "/^%$1\$/,/^%$2\$/p" "${INSTALLERS}/rpm/laprdus.spec" | sed '1d;$d'; }

# Installs (or updates) and removes the package of format $1.
install_format() {
    case "$1" in
        deb) run "${WORK}/postinst" configure ;;
        rpm) run bash "${WORK}/post" 1 ;;
        arch) run bash -c '. "$0"; post_upgrade' "${WORK}/laprdus.install" ;;
        tarball) run "${TARBALL}/install.sh" ;;
        script) run "${WORK}/speechd-configure.sh" install ;;
    esac
}
remove_format() {
    case "$1" in
        deb) run "${WORK}/postrm" remove ;;
        rpm) run bash "${WORK}/preun" 0 ;;
        arch) run bash -c '. "$0"; pre_remove; post_remove' "${WORK}/laprdus.install" ;;
        tarball) run "${USR_LOCAL}/share/laprdus/uninstall.sh" ;;
        script) run "${WORK}/speechd-configure.sh" remove ;;
    esac
}

adapt "${INSTALLERS}/deb/debian/laprdus.postinst" "${WORK}/postinst" 0
adapt "${INSTALLERS}/deb/debian/laprdus.postrm" "${WORK}/postrm" 0
adapt "${INSTALLERS}/arch/laprdus.install" "${WORK}/laprdus.install" 0
adapt "${INSTALLERS}/scripts/speechd-configure.sh" "${WORK}/speechd-configure.sh" 0
scriptlet post preun >"${WORK}/spec" && adapt "${WORK}/spec" "${WORK}/post" 0
scriptlet preun postun >"${WORK}/spec" && adapt "${WORK}/spec" "${WORK}/preun" 0
printf '\nldconfig() { :; }\n' >>"${WORK}/laprdus.install"

# The settings of speechd.conf: no comment, no empty line.
settings() { grep -v '^#' "${CONF}" | grep . || true; }

ESPEAK='AddModule "espeak-ng" "sd_espeak-ng" "espeak-ng.conf"'
LAPRDUS='AddModule "laprdus" "sd_laprdus" "laprdus.conf"'
LANGUAGES=
for language in hr sr hr-HR sr-RS bs bs-BA sl sl-SI; do
    LANGUAGES="${LANGUAGES}LanguageDefaultModule \"${language}\" \"laprdus\"
"
done
LANGUAGES="${LANGUAGES%?}"
MINE='DefaultVolume 80
LanguageDefaultModule "en" "espeak-ng"
# My note
DefaultRate 40'
# What version 1.0 wrote, without the last line "# END LAPRDUS TTS"
NO_END="# BEGIN LAPRDUS TTS
# LaprdusTTS - Croatian/Serbian Text-to-Speech
# Added automatically by package installation
${LAPRDUS}

# Set LaprdusTTS as default for Croatian and Serbian
LanguageDefaultModule \"hr\" \"laprdus\"
LanguageDefaultModule \"sr\" \"laprdus\"
LanguageDefaultModule \"hr-HR\" \"laprdus\"
LanguageDefaultModule \"sr-RS\" \"laprdus\""

for format in deb rpm arch tarball script; do
    system "LogLevel 3"
    install_format "${format}" >/dev/null
    check "${format}: the languages, and no module where Speech Dispatcher finds them itself" "$(settings)" "LogLevel 3
${LANGUAGES}"
    install_format "${format}" >/dev/null
    check "${format}: once" "$(grep -c '^# BEGIN LAPRDUS' "${CONF}")" 1
    echo "${MINE}" >>"${CONF}"
    remove_format "${format}" >/dev/null
    check "${format}: removed again, and nothing else" "$(grep . "${CONF}")" "LogLevel 3
${MINE}"

    system "${ESPEAK}
#${LAPRDUS}"
    install_format "${format}" >/dev/null
    check "${format}: a line that is commented out is no entry of the module" "$(settings)" "${ESPEAK}
${LAPRDUS}
${LANGUAGES}"

    system "${ESPEAK}
  ${LAPRDUS}"
    install_format "${format}" >/dev/null
    check "${format}: the user's own entry is one" "$(grep -c "^ *${LAPRDUS}" "${CONF}")" 1

    # The user's settings behind a block whose last line is gone
    system "${ESPEAK}
${NO_END}
${MINE}"
    if [ "${format}" != script ]; then # it knows no block of before
        install_format "${format}" >/dev/null
        check "${format}: an update of a block without its end" "$(settings)" "${ESPEAK}
$(grep -v '^#' <<<"${MINE}")
${LAPRDUS}
${LANGUAGES}"
        sed -i '/^# END LAPRDUS TTS/d' "${CONF}"
        echo "${MINE}" >>"${CONF}"
        remove_format "${format}" >/dev/null
        check "${format}: the removal of one" "$(grep . "${CONF}")" "${ESPEAK}
${MINE}
${MINE}"
    else
        remove_format "${format}" >/dev/null
        check "${format}: the removal of one" "$(grep . "${CONF}")" "${ESPEAK}
${MINE}"
    fi
done

[ "${FAILED}" -eq 0 ] && echo "all passed"
exit "${FAILED}"
