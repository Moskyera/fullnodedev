#!/usr/bin/env bash
# Preserve the existing HBIT service's two-argument readiness command.
set -euo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
exec python3 -I "$here/hbit-db1.py" --wait "$@"
