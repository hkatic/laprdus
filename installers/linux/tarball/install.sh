#!/bin/bash
#
# LaprdusTTS Installation Script
#

set -e

# Debian's "su" leaves the folder of ldconfig out of the PATH, which ended this
# script halfway (ISSUES.md I-297)
PATH="${PATH}:/usr/sbin:/sbin"

case "${1:-}" in
    -*)
        echo "Usage: $0 [prefix]  (default: /usr/local)" >&2
        exit 1
        ;;
esac
# A prefix is one of the folder the script is started in, but the files are
# beside the script: started from another folder it installed what that one had
# in its own bin (ISSUES.md I-297)
PREFIX="$(realpath -ms -- "${1:-/usr/local}")"
cd "$(dirname "${BASH_SOURCE[0]}")"

SPEECHD_CONF="/etc/speech-dispatcher/speechd.conf"
MARKER_START="# BEGIN LAPRDUS TTS"
MARKER_END="# END LAPRDUS TTS"

echo "Installing LaprdusTTS to ${PREFIX}..."

# Check for root if installing to system directories
if [[ "${PREFIX}" == "/usr" || "${PREFIX}" == "/usr/local" ]]; then
    if [[ $EUID -ne 0 ]]; then
        echo "Error: Installing to ${PREFIX} requires root privileges."
        echo "Run: sudo ./install.sh ${PREFIX}"
        exit 1
    fi
fi

# Detect the correct library directory.
# Debian/Ubuntu use multiarch paths (e.g. /usr/lib/x86_64-linux-gnu/).
# Fedora/RHEL use /usr/lib64/ for 64-bit.
detect_lib_dir() {
    local prefix="$1"

    # For /usr prefix, try to use the distro's native library path
    if [[ "${prefix}" == "/usr" ]]; then
        # Try Debian/Ubuntu multiarch path first
        local multiarch
        multiarch=$(dpkg-architecture -qDEB_HOST_MULTIARCH 2>/dev/null || true)
        if [ -n "$multiarch" ] && [ -d "/usr/lib/${multiarch}" ]; then
            echo "/usr/lib/${multiarch}"
            return
        fi
        # Try Fedora/RHEL lib64
        if [ -d "/usr/lib64" ] && [ "$(uname -m)" = "x86_64" ]; then
            echo "/usr/lib64"
            return
        fi
    fi

    # Default: PREFIX/lib
    echo "${prefix}/lib"
}

LIB_DIR=$(detect_lib_dir "${PREFIX}")

# Create directories
mkdir -p "${PREFIX}/bin"
mkdir -p "${LIB_DIR}"
mkdir -p "${PREFIX}/share/laprdus"
mkdir -p "${PREFIX}/share/doc/laprdus"
mkdir -p "${PREFIX}/include/laprdus"

# Install files. Each old file is removed first: a program that is running cannot be
# written into ("Text file busy"), and "set -e" would end an update halfway while Speech
# Dispatcher has the old module loaded (ISSUES.md I-297).
cp -v --remove-destination bin/* "${PREFIX}/bin/"
cp -Pv --remove-destination lib/*.so* "${LIB_DIR}/"
# What version 1.0 installed and no version since has
rm -f "${PREFIX}/share/laprdus/Vlado.bin" "${PREFIX}/include/laprdus/types.hpp" "${PREFIX}/include/laprdus/laprdus.hpp"
cp -v share/laprdus/* "${PREFIX}/share/laprdus/"
cp -v share/doc/laprdus/* "${PREFIX}/share/doc/laprdus/"
cp -v include/laprdus/* "${PREFIX}/include/laprdus/"

# Install Speech Dispatcher module to the SYSTEM modules directory
# Speech Dispatcher only looks in its own module dir (e.g. /usr/lib64/speech-dispatcher-modules/)
MODULE_INSTALLED=
MODULE_NOTE=
if [ -d lib/speech-dispatcher-modules ] && [ -n "$(ls -A lib/speech-dispatcher-modules/ 2>/dev/null)" ]; then
    # Detect the system speechd module directory
    # "|| true": without pkg-config, or without Speech Dispatcher's .pc file
    # (it comes with the development package on Debian, and Arch has none),
    # the failed command would end the script under "set -e" before the
    # fallback below.
    SD_MODULE_DIR=$(pkg-config --variable=modulebindir speech-dispatcher 2>/dev/null || true)
    if [ -z "$SD_MODULE_DIR" ]; then
        # Fallback: the first known location that holds one of Speech
        # Dispatcher's own modules (sd_dummy, sd_espeak-ng, ...). Fedora:
        # /usr/lib64/speech-dispatcher-modules; Debian and Ubuntu:
        # /usr/lib/speech-dispatcher-modules; Arch:
        # /usr/lib/speech-dispatcher/speech-dispatcher-modules.
        for dir in /usr/lib64/speech-dispatcher-modules /usr/lib/speech-dispatcher-modules \
            /usr/lib/speech-dispatcher/speech-dispatcher-modules /usr/lib/*/speech-dispatcher-modules \
            /usr/libexec/speech-dispatcher-modules; do
            for module in "$dir"/sd_*; do
                if [ -x "$module" ] && [ "${module##*/}" != sd_laprdus ]; then
                    SD_MODULE_DIR="$dir"
                    break 2
                fi
            done
        done
    fi
    if [ -n "$SD_MODULE_DIR" ] && { [ -w "$SD_MODULE_DIR" ] || [ $EUID -eq 0 ]; }; then
        mkdir -p "${SD_MODULE_DIR}"
        if [[ "${PREFIX}" == "/usr/local" || "${SD_MODULE_DIR}" == "${PREFIX}"/* ]]; then
            cp -v --remove-destination lib/speech-dispatcher-modules/* "${SD_MODULE_DIR}/"
        else
            # The module looks for the voices above the folder it is in, then
            # in /usr and /usr/local. With another prefix it is put beside
            # them, and Speech Dispatcher gets a link to it.
            mkdir -p "${PREFIX}/lib/speech-dispatcher-modules"
            cp -v --remove-destination lib/speech-dispatcher-modules/* "${PREFIX}/lib/speech-dispatcher-modules/"
            ln -sfv "${PREFIX}/lib/speech-dispatcher-modules/sd_laprdus" "${SD_MODULE_DIR}/"
        fi
        MODULE_INSTALLED=1
    elif [ -n "$SD_MODULE_DIR" ]; then
        MODULE_NOTE="That needs root: sudo ./install.sh"
    else
        MODULE_NOTE="Speech Dispatcher was not found: install it and run this script again."
    fi
fi

# Install Speech Dispatcher config (only if we have permissions)
if [ -n "$MODULE_INSTALLED" ] && [ -d etc/speech-dispatcher/modules ] &&
    [ -n "$(ls -A etc/speech-dispatcher/modules/ 2>/dev/null)" ]; then
    if [ -w /etc/speech-dispatcher/modules ] || [ $EUID -eq 0 ]; then
        mkdir -p /etc/speech-dispatcher/modules
        cp -v etc/speech-dispatcher/modules/* /etc/speech-dispatcher/modules/
    else
        echo "Note: Skipping /etc/speech-dispatcher/modules/ (requires root)"
        echo "      For Speech Dispatcher, run: sudo cp etc/speech-dispatcher/modules/* /etc/speech-dispatcher/modules/"
    fi
fi

# Ensure the library is findable by the dynamic linker
if [ $EUID -eq 0 ]; then
    # Standard paths that ldconfig always searches don't need ld.so.conf.d entries
    case "${LIB_DIR}" in
        /lib|/usr/lib|/lib64|/usr/lib64|/lib/x86_64-linux-gnu|/usr/lib/x86_64-linux-gnu)
            # Built-in or already configured path, no extra config needed
            ;;
        *)
            if [ -d /etc/ld.so.conf.d ]; then
                echo "${LIB_DIR}" > /etc/ld.so.conf.d/laprdus.conf
                echo "Added ${LIB_DIR} to library search path (/etc/ld.so.conf.d/laprdus.conf)"
            fi
            ;;
    esac

    ldconfig
fi

# Install uninstall script to a known location so it persists after tarball cleanup
UNINSTALL_DEST="${PREFIX}/share/laprdus/uninstall.sh"
cat > "${UNINSTALL_DEST}" << 'UNINSTALL_INNER_EOF'
#!/bin/bash
#
# LaprdusTTS Uninstallation Script
#

set -e

# Debian's "su" leaves the folder of ldconfig out of the PATH
PATH="${PATH}:/usr/sbin:/sbin"

case "${1:-}" in
    -*)
        echo "Usage: $0  (removes the installation it belongs to)" >&2
        exit 1
        ;;
esac

# Determine PREFIX from this script's location
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PREFIX="$(cd "${SCRIPT_DIR}/../.." && pwd)"

SPEECHD_CONF="/etc/speech-dispatcher/speechd.conf"
MARKER_START="# BEGIN LAPRDUS TTS"
MARKER_END="# END LAPRDUS TTS"

echo "Uninstalling LaprdusTTS from ${PREFIX}..."

# Check for root if uninstalling from system directories
if [[ "${PREFIX}" == "/usr" || "${PREFIX}" == "/usr/local" ]]; then
    if [[ $EUID -ne 0 ]]; then
        echo "Error: Uninstalling from ${PREFIX} requires root privileges."
        echo "Run: sudo $0"
        exit 1
    fi
fi

# Takes our block out of speechd.conf. Without its last line the range of sed
# would run to the end of the file, and the user's own settings behind it would
# go too (ISSUES.md I-314): there only the lines we have written are removed.
remove_block() {
    if grep -q "$MARKER_END" "$SPEECHD_CONF"; then
        sed -i "/$MARKER_START/,/$MARKER_END/d" "$SPEECHD_CONF"
    else
        sed -i -E "/$MARKER_START/,\$ {
            /^# .*(LAPRDUS TTS|LaprdusTTS)/d
            /^# (Added automatically by package|Module is auto-detected by Speech)/d
            /^(AddModule|LanguageDefaultModule \"(hr|sr|bs|sl)[^\"]*\") \"laprdus\"/d
        }" "$SPEECHD_CONF"
    fi
}

# Remove Speech Dispatcher configuration. Without root this and the module are
# those of another installation, a package's: they stay, and the user's own is
# removed all the same.
if [ -w "$SPEECHD_CONF" ]; then
    if grep -q "$MARKER_START" "$SPEECHD_CONF" 2>/dev/null; then
        echo "Removing LaprdusTTS from Speech Dispatcher configuration..."
        remove_block
    fi
    # Also remove language-only block if present
    sed -i '/# BEGIN LAPRDUS TTS LANGUAGES/,/# END LAPRDUS TTS LANGUAGES/d' "$SPEECHD_CONF" 2>/dev/null || true
fi

# Remove files
rm -fv "${PREFIX}/bin/laprdus"

# Remove library from all possible locations
rm -fv "${PREFIX}/lib/liblaprdus.so"*
# Debian/Ubuntu multiarch path
multiarch=$(dpkg-architecture -qDEB_HOST_MULTIARCH 2>/dev/null || true)
if [ -n "$multiarch" ]; then
    rm -fv "${PREFIX}/lib/${multiarch}/liblaprdus.so"*
fi
# Fedora lib64 path
rm -fv "${PREFIX}/lib64/liblaprdus.so"* 2>/dev/null || true

# Remove Speech Dispatcher module from system modules directory
# "|| true": without pkg-config, or without Speech Dispatcher's .pc file
# (it comes with the development package on Debian), the failed command
# would end the script under "set -e" before the fallback below.
SD_MODULE_DIR=$(pkg-config --variable=modulebindir speech-dispatcher 2>/dev/null || true)
if [ -w "$SD_MODULE_DIR" ]; then
    rm -fv "${SD_MODULE_DIR}/sd_laprdus"
fi
# Every location install.sh may have chosen (Fedora, Debian and Ubuntu,
# Arch, other multiarch folders)
for dir in /usr/lib64/speech-dispatcher-modules /usr/lib/speech-dispatcher-modules \
    /usr/lib/speech-dispatcher/speech-dispatcher-modules /usr/lib/*/speech-dispatcher-modules \
    /usr/libexec/speech-dispatcher-modules; do
    if [ -w "$dir" ]; then rm -fv "${dir}/sd_laprdus"; fi
done
# Also remove from prefix in case it was installed there
rm -fv "${PREFIX}/lib/speech-dispatcher-modules/sd_laprdus"

# Remove system config files (only if we have permissions)
if [ -w /etc/speech-dispatcher/modules ] || [ $EUID -eq 0 ]; then
    rm -fv /etc/speech-dispatcher/modules/laprdus.conf
fi

# Remove ldconfig conf if it exists
if [ $EUID -eq 0 ] && [ -f /etc/ld.so.conf.d/laprdus.conf ]; then
    rm -fv /etc/ld.so.conf.d/laprdus.conf
fi

# Remove include files
rm -rfv "${PREFIX}/include/laprdus"

# Remove data and doc directories (removes uninstall script too)
rm -rfv "${PREFIX}/share/doc/laprdus"
rm -rfv "${PREFIX}/share/laprdus"

# Update library cache (only if we have permissions)
if command -v ldconfig &> /dev/null && [ $EUID -eq 0 ]; then
    ldconfig
fi

# Restart Speech Dispatcher so it stops using the removed module
restart_speechd() {
    systemctl try-restart speech-dispatcher 2>/dev/null || true
    for uid in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $1}'); do
        systemctl --user -M "${uid}@" try-restart speech-dispatcher 2>/dev/null || true
    done
    # Fallback: kill any remaining speech-dispatcher processes to force
    # a clean restart on next client connection (via socket activation)
    killall speech-dispatcher 2>/dev/null || true
}
restart_speechd

echo ""
echo "LaprdusTTS uninstalled."
UNINSTALL_INNER_EOF
chmod +x "${UNINSTALL_DEST}"
echo "Installed uninstall script to ${UNINSTALL_DEST}"

# Restart Speech Dispatcher so it picks up the new module
restart_speechd() {
    systemctl try-restart speech-dispatcher 2>/dev/null || true
    for uid in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $1}'); do
        systemctl --user -M "${uid}@" try-restart speech-dispatcher 2>/dev/null || true
    done
}

# Takes our block out of speechd.conf. Without its last line the range of sed
# would run to the end of the file, and the user's own settings behind it would
# go too (ISSUES.md I-314): there only the lines we have written are removed.
remove_block() {
    if grep -q "$MARKER_END" "$SPEECHD_CONF"; then
        sed -i "/$MARKER_START/,/$MARKER_END/d" "$SPEECHD_CONF"
    else
        sed -i -E "/$MARKER_START/,\$ {
            /^# .*(LAPRDUS TTS|LaprdusTTS)/d
            /^# (Added automatically by package|Module is auto-detected by Speech)/d
            /^(AddModule|LanguageDefaultModule \"(hr|sr|bs|sl)[^\"]*\") \"laprdus\"/d
        }" "$SPEECHD_CONF"
    fi
}

# Configure Speech Dispatcher automatically
configure_speechd() {
    if [ ! -f "$SPEECHD_CONF" ]; then
        echo "Note: Speech Dispatcher config not found."
        echo "LaprdusTTS will be available once Speech Dispatcher is configured."
        return 0
    fi

    # Check if we have write permissions
    if [ ! -w "$SPEECHD_CONF" ] && [ $EUID -ne 0 ]; then
        echo "Note: Cannot configure Speech Dispatcher (requires root)"
        return 0
    fi

    # Check if already configured
    if grep -q "$MARKER_START" "$SPEECHD_CONF" 2>/dev/null; then
        # A block written by a version that did not know Slovenian (or
        # Bosnian) yet is removed here and written again below.
        if grep -q 'LanguageDefaultModule "sl" "laprdus"' "$SPEECHD_CONF" 2>/dev/null; then
            echo "LaprdusTTS already configured in Speech Dispatcher."
            return 0
        fi
        remove_block
    fi

    # Check for existing manual configuration
    if grep -q '^[[:space:]]*AddModule.*"laprdus"' "$SPEECHD_CONF" 2>/dev/null; then
        echo "Note: Existing LaprdusTTS module entry found."
        return 0
    fi

    echo "Configuring Speech Dispatcher for LaprdusTTS..."

    # Speech Dispatcher 0.12+ uses module autodetection when no AddModule
    # lines are present. Adding an AddModule disables autodetection and
    # hides the other installed modules.
    if grep -q '^[[:space:]]*AddModule' "$SPEECHD_CONF" 2>/dev/null; then
        # Explicit module mode: other modules are listed, add ours too
        cat >> "$SPEECHD_CONF" << 'SPEECHD_EOF'

# BEGIN LAPRDUS TTS
# LaprdusTTS - Croatian/Serbian/Bosnian/Slovenian Text-to-Speech
# Added automatically by package installation
AddModule "laprdus" "sd_laprdus" "laprdus.conf"

# Set LaprdusTTS as default for Croatian, Serbian, Bosnian and Slovenian
LanguageDefaultModule "hr" "laprdus"
LanguageDefaultModule "sr" "laprdus"
LanguageDefaultModule "hr-HR" "laprdus"
LanguageDefaultModule "sr-RS" "laprdus"
LanguageDefaultModule "bs" "laprdus"
LanguageDefaultModule "bs-BA" "laprdus"
LanguageDefaultModule "sl" "laprdus"
LanguageDefaultModule "sl-SI" "laprdus"
# END LAPRDUS TTS
SPEECHD_EOF
    else
        # Autodetection mode (SD 0.12+): do NOT add AddModule
        cat >> "$SPEECHD_CONF" << 'SPEECHD_EOF'

# BEGIN LAPRDUS TTS
# LaprdusTTS - Croatian/Serbian/Bosnian/Slovenian Text-to-Speech
# Module is auto-detected by Speech Dispatcher (no AddModule needed)

# Set LaprdusTTS as default for Croatian, Serbian, Bosnian and Slovenian
LanguageDefaultModule "hr" "laprdus"
LanguageDefaultModule "sr" "laprdus"
LanguageDefaultModule "hr-HR" "laprdus"
LanguageDefaultModule "sr-RS" "laprdus"
LanguageDefaultModule "bs" "laprdus"
LanguageDefaultModule "bs-BA" "laprdus"
LanguageDefaultModule "sl" "laprdus"
LanguageDefaultModule "sl-SI" "laprdus"
# END LAPRDUS TTS
SPEECHD_EOF
    fi

    echo "LaprdusTTS configured in Speech Dispatcher."
}

# Configure Speech Dispatcher if module was installed, and restart it to pick
# up the new module
if [ -n "$MODULE_INSTALLED" ]; then
    configure_speechd
    restart_speechd
fi

echo ""
echo "LaprdusTTS installed successfully!"
echo ""
echo "To test, run:"
echo "  ${PREFIX}/bin/laprdus \"Dobar dan!\""
echo ""
if [ -n "$MODULE_INSTALLED" ]; then
    echo "For Orca screen reader users:"
    echo "  Speech Dispatcher has been configured and restarted."
    echo "  If Orca still doesn't see LaprdusTTS, restart Orca or run:"
    echo "    systemctl --user restart speech-dispatcher"
else
    echo "The module for Speech Dispatcher, and so for Orca, was not installed."
    echo "${MODULE_NOTE}"
fi
echo ""
echo "To uninstall later, run:"
if [ $EUID -eq 0 ]; then
    echo "  sudo ${PREFIX}/share/laprdus/uninstall.sh"
else
    echo "  ${PREFIX}/share/laprdus/uninstall.sh"
fi
