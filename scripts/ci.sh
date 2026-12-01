#!/bin/sh
# Full verification in the reference Linux environment.
set -eu
unset DISPLAY SESSION_MANAGER
sh scripts/ci-build.sh
python3 scripts/ci-tests.py "$@"
