#!/bin/sh
# Full local verification; Actions reuses the build across isolated test shards.
set -eu
unset DISPLAY SESSION_MANAGER
sh scripts/ci-build.sh
python3 scripts/ci-tests.py "$@"
