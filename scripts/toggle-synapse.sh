#!/bin/bash
# Toggle Synapse window visibility
# Bind this script to a COSMIC shortcut (Super+Shift+S recommended)

APP_NAME="synapse"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BINARY="$SCRIPT_DIR/../src-tauri/target/release/$APP_NAME"

if pgrep -f "target/release/$APP_NAME" > /dev/null 2>&1; then
  # App is running — toggle via window focus
  WID=$(xdotool search --name "Synapse" 2>/dev/null | head -1)
  if [[ -n "$WID" ]]; then
    ACTIVE=$(xdotool getactivewindow 2>/dev/null)
    if [[ "$WID" == "$ACTIVE" ]]; then
      xdotool windowminimize "$WID" 2>/dev/null
    else
      xdotool windowactivate "$WID" 2>/dev/null
    fi
  fi
else
  # App not running — check binary exists and is fresh
  if [[ ! -f "$BINARY" ]]; then
    notify-send "Synapse" "❌ Binaire absent — lance: bash scripts/build.sh" 2>/dev/null
    exit 1
  fi

  # Warn if binary is older than 7 days
  BINARY_AGE=$(( ($(date +%s) - $(date -r "$BINARY" +%s)) / 86400 ))
  if [[ "$BINARY_AGE" -gt 7 ]]; then
    notify-send "Synapse" "⚠️ Binaire date de ${BINARY_AGE}j — rebuild recommandé" 2>/dev/null
  fi

  "$BINARY" &
fi
