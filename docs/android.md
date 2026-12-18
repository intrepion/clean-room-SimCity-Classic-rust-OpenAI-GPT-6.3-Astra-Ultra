# Ebbstreet for Android

Bellwether Cut runs entirely on the device. Android owns touch, keyboard focus, text, file selection and pacing. The Rust library owns the city, forecasts, save format, rules and map. No account, network permission or external storage permission is required. The debug package targets Android 17, API 37, and supports Android 10, API 29, or newer on ARM64 and x86-64. The API floor limits the device matrix. Older Android versions and 32-bit devices have not been qualified.

## Build and install

Use a Linux x86-64 host or Mac with Bash, [rustup](https://rustup.rs/), [Temurin 27.0.1.1+4](https://adoptium.net/temurin/releases/?version=27), and the [Android command-line tools](https://developer.android.com/studio#command-tools). In Android Studio, install **Android SDK Command-line Tools (latest)** in SDK Manager. Set `JAVA_HOME` to that JDK and `ANDROID_HOME` to the SDK shown in SDK Manager. Typical SDK defaults are `$HOME/Android/Sdk` on Linux and `$HOME/Library/Android/sdk` on macOS.

From the repository root, install the pinned platform, compiler and NDK. Review the SDK licenses when prompted.

```bash
cd mobile/android
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
sdkmanager 'platform-tools' 'platforms;android-37.2' 'build-tools;37.0.0' 'ndk;30.0.16248370'
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/30.0.16248370"
./build-native.sh
./gradlew --no-daemon testDebugUnitTest assembleDebug
adb devices
adb install -r build/outputs/apk/debug/*.apk
adb shell am start -n org.ebbstreet.game/.MainActivity
```

Choose one connected device with USB debugging enabled or launch a recent ARM64 or x86-64 emulator. If several are connected, use `adb -s SERIAL`. Rerun the Rust build after changes to the engine, graphics or bridge. The Gradle preflight checks for both libraries but cannot tell if they are stale. Android Studio can open `mobile/android` directly after the native build.

The Android workflow uses a hosted Linux x86-64 runner. It checks the Gradle wrapper digest, builds both shared libraries, runs JVM tests, assembles a debug APK, verifies the two libraries inside it and retains the artifact for seven days. This check does not exercise a device. No store signing is configured. The NDK build script does not support Windows or Linux ARM64 hosts. On any host with Kotlin 2.5.0 and a compatible Java runtime, run the clock, branch-preservation and bounded-import tests without the SDK.

```bash
cd mobile/android
./test-controls.sh
```

From `mobile/android`, clean generated Android and Rust outputs without touching saves or retained benchmark results.

```bash
./gradlew clean
cargo clean --manifest-path ../bridge/Cargo.toml --target-dir ../bridge/target
rm -f src/main/jniLibs/{arm64-v8a,x86_64}/libebbstreet_mobile.so
```

## Device acceptance check

1. Turn on airplane mode. The first launch starts paused at low tide. Inspect the lane, then open the Ferry preview. Dismiss it and confirm that the treasury is unchanged. Build the ferry for 16 coins.
2. Use **Step**, then **Next tide**. The high tide view should show four workers. Test playback at 1×, 4× and 16×. Switch apps, wait and return. Time should remain paused. At the end of cycle ten, playback pauses to show the outcome. Further play is possible.
3. Tap **Save**, then **Export** to create a JSON document. Advance another tide and import that document. Check that the old and later states are both in **Load**. Invalid or oversized imports must leave the active city unchanged. After a process restart, use **Load** to reopen the desired snapshot.
4. Test rotation, large font scaling, TalkBack reading order, hardware keyboard focus and a device with no usable graphics adapter. Controls and forecasts must remain usable when the chart is unavailable.

## Boundaries and costs

- The Kotlin object `org.ebbstreet.game.Native` exposes `command(String): String` and `rgba(): ByteArray?`. Commands and JSON replies come from [the Rust bridge](../mobile/bridge/src/lib.rs). A monotonic host clock requests whole ticks, carries fractional elapsed time and never advances a background city. Pacing pauses at the goal and on previews, lifecycle interruptions and storage actions.
- The shared raw wgpu renderer draws on a single worker thread. Each successful readback returns 960 × 600 × 4 = 2,304,000 bytes, followed by a JNI byte-array copy, a bitmap copy and possible compositor upload. The client coalesces pending changes and requests a new chart on tide, crossing or housing changes. The Android chart is a still view between changes. Statistics update during play. Frame latency, power cost, hardware acceleration, thermal behavior and real device accessibility remain unmeasured.
- Save, pause and city replacement create immutable files under the app's private files directory. Identical saves reuse their file. A matching tick and hash with different contents gets a new suffix. User-directed import and export use the system document picker. Reads use a 4 MiB limit plus strict UTF-8 decoding before Rust validates the save. Local snapshots are synchronous and accumulate until app data is cleared. Export before uninstalling or clearing app data. Platform backup is disabled. No remote sync is implemented.
- The interface uses native platform widgets, scalable text, descriptive labels and a text equivalent of the crossing. It currently uses English only. Device tests and Android coverage are separate from root Rust coverage. A successful assembly does not establish accessibility or performance.

## Pins and provenance

The client uses the repository Rust toolchain and the bridge Cargo lockfile. Gradle wrapper scripts and JAR are generated by [Gradle 9.9.4](https://services.gradle.org/versions/current), Apache-2.0, with distribution SHA-256 pinned in `gradle-wrapper.properties`. Buildscript and debug runtime dependency graphs are locked. Update locks intentionally with `./gradlew --write-locks dependencies --configuration debugRuntimeClasspath` and the same command for `debugUnitTestRuntimeClasspath`.

The [Android Gradle plugin registry](https://dl.google.com/dl/android/maven2/com/android/tools/build/gradle/maven-metadata.xml) supplied 9.5.3. Android Gradle Plugin uses built-in Kotlin support with [Kotlin 2.5.0](https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-stdlib/maven-metadata.xml) explicitly selected. Both projects use Apache-2.0. Kotlin test uses JUnit 4.13.2 (EPL-1.0) and Hamcrest Core 1.3 (BSD-3-Clause) transitively on the test classpath only. The [SDK package index](https://dl.google.com/android/repository/repository2-3.xml) and [NDK releases](https://developer.android.com/ndk/downloads) supply the platform, build tools and r30 LTS. SDK Manager and adb are host utilities from the local SDK installation. The Kotlin interface is original and all game art comes from the shared renderer.
