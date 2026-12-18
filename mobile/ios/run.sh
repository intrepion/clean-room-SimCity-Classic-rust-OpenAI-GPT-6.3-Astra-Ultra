#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
app=target/products/Release-iphonesimulator/Ebbstreet.app
if [[ ! -x "$app/Ebbstreet" ]]; then
  echo "Run bash mobile/ios/build.sh first." >&2
  exit 1
fi
device="${1:-}"
if [[ -z "$device" ]]; then
  device=$(xcrun simctl list devices available --json | python3 -c '
import json, sys
devices = json.load(sys.stdin)["devices"]
phones = [d for runtime, group in devices.items() if "iOS-" in runtime
          and int(runtime.split("iOS-")[1].split("-")[0]) >= 17
          for d in group if d["name"].startswith("iPhone")]
if not phones:
    sys.exit("Install an iOS 17+ simulator in Xcode Settings > Components.")
print(next((d for d in phones if d["state"] == "Booted"), phones[-1])["udid"])
')
fi
xcrun simctl bootstatus "$device" -b
if [[ -z "${CI:-}" ]]; then open -a Simulator --args -CurrentDeviceUDID "$device"; fi
xcrun simctl install "$device" "$app"
launch=$(xcrun simctl launch --terminate-running-process "$device" com.intrepion.ebbstreet)
echo "$launch"
if [[ "${CI:-}" == true ]]; then
  sleep 5
  kill -0 "${launch##* }"
fi
