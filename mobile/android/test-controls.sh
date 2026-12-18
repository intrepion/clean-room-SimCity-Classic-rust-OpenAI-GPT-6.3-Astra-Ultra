#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
kotlinc -Werror src/main/kotlin/org/ebbstreet/game/Clock.kt src/main/kotlin/org/ebbstreet/game/SaveFiles.kt src/test/kotlin/org/ebbstreet/game/ControlTest.kt -include-runtime -d build/controls.jar
java -jar build/controls.jar
