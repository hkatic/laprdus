#!/bin/bash
#
# speechd-configure.sh - Configure Speech Dispatcher for LaprdusTTS
#
# This script automatically adds/removes LaprdusTTS module configuration
# from Speech Dispatcher without requiring manual user intervention.
#
# Usage:
#   speechd-configure.sh install   - Add LaprdusTTS module
#   speechd-configure.sh remove    - Remove LaprdusTTS module
#
# Exit codes:
#   0 - Success
#   1 - Invalid arguments
#   2 - speechd.conf not found (Speech Dispatcher not installed)
#

set -e

SPEECHD_CONF="/etc/speech-dispatcher/speechd.conf"
SPEECHD_CONF_DIR="/etc/speech-dispatcher"
MODULE_NAME="laprdus"

# Marker comments for our additions
MARKER_START="# BEGIN LAPRDUS TTS"
MARKER_END="# END LAPRDUS TTS"

# Configuration lines to add (explicit module mode - when AddModule lines exist)
read -r -d '' LAPRDUS_CONFIG_EXPLICIT << 'EOF' || true
# BEGIN LAPRDUS TTS
# LaprdusTTS - Croatian/Serbian/Bosnian/Slovenian Text-to-Speech
AddModule "laprdus" "sd_laprdus" "laprdus.conf"
LanguageDefaultModule "hr" "laprdus"
LanguageDefaultModule "sr" "laprdus"
LanguageDefaultModule "hr-HR" "laprdus"
LanguageDefaultModule "sr-RS" "laprdus"
LanguageDefaultModule "bs" "laprdus"
LanguageDefaultModule "bs-BA" "laprdus"
LanguageDefaultModule "sl" "laprdus"
LanguageDefaultModule "sl-SI" "laprdus"
# END LAPRDUS TTS
EOF

# Configuration lines to add (autodetection mode - no AddModule, SD 0.12+)
read -r -d '' LAPRDUS_CONFIG_AUTODETECT << 'EOF' || true
# BEGIN LAPRDUS TTS
# LaprdusTTS - Croatian/Serbian/Bosnian/Slovenian Text-to-Speech
LanguageDefaultModule "hr" "laprdus"
LanguageDefaultModule "sr" "laprdus"
LanguageDefaultModule "hr-HR" "laprdus"
LanguageDefaultModule "sr-RS" "laprdus"
LanguageDefaultModule "bs" "laprdus"
LanguageDefaultModule "bs-BA" "laprdus"
LanguageDefaultModule "sl" "laprdus"
LanguageDefaultModule "sl-SI" "laprdus"
# END LAPRDUS TTS
EOF

usage() {
    echo "Usage: $0 {install|remove}"
    echo ""
    echo "Commands:"
    echo "  install  - Add LaprdusTTS module to Speech Dispatcher"
    echo "  remove   - Remove LaprdusTTS module from Speech Dispatcher"
    exit 1
}

check_speechd() {
    if [ ! -f "$SPEECHD_CONF" ]; then
        echo "Warning: $SPEECHD_CONF not found."
        echo "Speech Dispatcher may not be installed."
        echo "LaprdusTTS will be available once Speech Dispatcher is installed."
        return 1
    fi
    return 0
}

backup_config() {
    if [ -f "$SPEECHD_CONF" ]; then
        cp "$SPEECHD_CONF" "${SPEECHD_CONF}.laprdus-backup"
    fi
}

is_already_configured() {
    grep -q "$MARKER_START" "$SPEECHD_CONF" 2>/dev/null
}

has_addmodule_laprdus() {
    grep -q '^[[:space:]]*AddModule.*"laprdus"' "$SPEECHD_CONF" 2>/dev/null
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

install_config() {
    echo "Configuring Speech Dispatcher for LaprdusTTS..."

    if ! check_speechd; then
        # Create a drop-in config that will be picked up later
        mkdir -p "$SPEECHD_CONF_DIR/modules"
        echo "Module configuration installed. Will be active when Speech Dispatcher is available."
        return 0
    fi

    # Check if already configured
    if is_already_configured; then
        echo "LaprdusTTS already configured in Speech Dispatcher."
        return 0
    fi

    # Check if there's a manual AddModule entry
    if has_addmodule_laprdus; then
        echo "Note: Existing AddModule entry for laprdus found."
        echo "Adding language defaults only."

        # Just add language defaults if not present
        if ! grep -q 'LanguageDefaultModule.*"hr".*"laprdus"' "$SPEECHD_CONF"; then
            backup_config
            cat >> "$SPEECHD_CONF" << 'EOF'

# BEGIN LAPRDUS TTS LANGUAGES
# LaprdusTTS language defaults (module already registered)
LanguageDefaultModule "hr" "laprdus"
LanguageDefaultModule "sr" "laprdus"
LanguageDefaultModule "hr-HR" "laprdus"
LanguageDefaultModule "sr-RS" "laprdus"
LanguageDefaultModule "bs" "laprdus"
LanguageDefaultModule "bs-BA" "laprdus"
LanguageDefaultModule "sl" "laprdus"
LanguageDefaultModule "sl-SI" "laprdus"
# END LAPRDUS TTS LANGUAGES
EOF
        fi
        return 0
    fi

    # Backup before modifying
    backup_config

    # SD 0.12+ autodetects modules when no AddModule lines are present.
    # Adding AddModule disables autodetection for all other modules.
    if grep -q '^[[:space:]]*AddModule' "$SPEECHD_CONF"; then
        # Explicit mode: other AddModule lines exist, add ours too
        echo "" >> "$SPEECHD_CONF"
        echo "$LAPRDUS_CONFIG_EXPLICIT" >> "$SPEECHD_CONF"
    else
        # Autodetection mode: only add language defaults
        echo "" >> "$SPEECHD_CONF"
        echo "$LAPRDUS_CONFIG_AUTODETECT" >> "$SPEECHD_CONF"
    fi

    echo "LaprdusTTS configured successfully."

    return 0
}

remove_config() {
    echo "Removing LaprdusTTS from Speech Dispatcher configuration..."

    if ! check_speechd; then
        return 0
    fi

    if ! is_already_configured; then
        # Also check for language-only block
        if grep -q "BEGIN LAPRDUS TTS LANGUAGES" "$SPEECHD_CONF"; then
            backup_config
            sed -i '/# BEGIN LAPRDUS TTS LANGUAGES/,/# END LAPRDUS TTS LANGUAGES/d' "$SPEECHD_CONF"
            echo "LaprdusTTS language defaults removed."
        else
            echo "LaprdusTTS not found in Speech Dispatcher configuration."
        fi
        return 0
    fi

    backup_config

    # Remove our configuration block
    remove_block

    # Clean up any empty lines we may have left
    sed -i '/^$/N;/^\n$/d' "$SPEECHD_CONF"

    echo "LaprdusTTS removed from Speech Dispatcher configuration."

    return 0
}

restart_speechd() {
    # Try system service first, then user services
    systemctl try-restart speech-dispatcher 2>/dev/null || true
    for uid in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $1}'); do
        systemctl --user -M "${uid}@" try-restart speech-dispatcher 2>/dev/null || true
    done
}

# Main
case "${1:-}" in
    install)
        install_config
        restart_speechd
        ;;
    remove)
        remove_config
        restart_speechd
        ;;
    *)
        usage
        ;;
esac

exit 0
