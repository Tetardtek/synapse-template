#!/bin/bash
# build.sh — Build Synapse proprement (frontend + backend + embed)
# Usage: bash scripts/build.sh

set -euo pipefail

cd "$(dirname "$0")/.."

BINARY="src-tauri/target/release/synapse"

echo "🔨 Building Synapse..."

# Kill l'ancien process si running
pkill -9 -f "target/release/synapse" 2>/dev/null || true
sleep 1

# Supprimer l'ancien binaire pour ne jamais lancer une version stale
rm -f "$BINARY"

# Build complet (frontend + rust + embed)
# Note: le bundling AppImage peut echouer (linuxdeploy) — on verifie le binaire apres
npx tauri build 2>&1 | grep -E "built|Compiling synapse|Finished|Built|Bundling" || true

# Verification post-build
if [[ ! -f "$BINARY" ]]; then
  echo "❌ Build failed — binaire absent"
  exit 1
fi

TIMESTAMP=$(date -r "$BINARY" +"%Y-%m-%d %H:%M:%S")
echo ""
echo "✅ Binary: $BINARY ($TIMESTAMP)"
echo "→ Lance avec: bash scripts/toggle-synapse.sh"
