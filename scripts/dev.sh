#!/bin/bash
set -eu
export FN_BUILD_CONTAINER=fn-kodi-213-amd-dev
bash scripts/build.sh
bash scripts/package.sh
