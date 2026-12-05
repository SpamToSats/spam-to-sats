#!/usr/bin/env bash
# Build the WKWebView resources without donations into out/ios/web.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
bash "$here/../web/build.sh" --ios
