# Surface Input for VITURE

An early open-source implementation of surface keyboard and virtual mouse input for Android, targeting Luma Ultra + Pro Neckband. **This is not yet a usable optical travel keyboard.** The supported standalone VITURE skeletal acquisition path is unresolved. No independent camera processing has been substituted for the existing tracking pipeline.

A stable desk or tray is required. No reliability guarantees are offered without a physical surface. User hardware testing confirms hand detection at laptop keyboard height while looking forward. Camera identity, fingertip accuracy and third-party background access remain unknown.

Mouse interaction uses index-finger **taps**, not physical finger tags. The intended keyboard and mouse occupy a calibrated physical surface. Looking-down aligned visualization is optional future work, dependent on supported coordinate/head-pose access.

## Available now

- Dependency-free Rust engine: surface plane projection, ten finger identities, velocity + height + lift hysteresis + debounce, simultaneous key state, confidence rejection, coherent motion suppression, mode switching and loss watchdog.
- Surface-relative keyboard hit testing and relative index-finger mouse movement, left/index, right/middle and middle/ring button state. Lift releases a held button; movement while held emits drag motion. These are abstract events, not Android mouse injection.
- CSV replay CLI, synthetic generator and local interactive trajectory viewer.
- Android IME with manual literal keyboard fallback, raw key delivery helper, setup/typing test, emergency release, Camera2 inventory, and accessibility cursor/touch-click/scroll helpers.
- Research, SDK findings, compatibility matrix and hardware procedure in [docs](docs/).

An optional JNI wrapper connects Android callers to the engine; no live provider or Android delivery worker is wired to it yet. Android optical input, continuous touch drag, full desktop mouse semantics, provider acquisition, calibration UI, repeat, sticky modifiers, two-finger scrolling recognition, automatic drift correction, and registered XR overlay remain outstanding. Android build verification is tracked in [status](docs/STATUS.md).

## Desktop development (Fedora)

Install Rust via your normal rustup installation, Python 3, and optionally `sudo dnf install python3-tkinter` for visualization.

```sh
cargo test
cargo clippy --all-targets -- -D warnings
python3 tools/synthetic.py > /tmp/surface-demo.csv
cargo run --bin replay < /tmp/surface-demo.csv
cargo run --bin replay -- --mouse < /tmp/surface-demo.csv
python3 tools/view_replay.py /tmp/surface-demo.csv
```

CSV records are `monotonic_seconds,finger,x,y,z,confidence`. Fingers 0–4 are left thumb through little, 5–9 right. Include all visible fingers at each timestamp; absent fingers are untracked. Coordinates must already be calibrated metres; origin is keyboard bottom-left, +x right, +y toward number row, +z above surface. Do not feed normalized monocular depth into this engine as metres. EOF releases held state.

## Android build and install

Install JDK 17, Gradle 8.9 and Android SDK platform 35/build-tools 35.0.0. Set `JAVA_HOME` and `ANDROID_HOME` to their installations. No proprietary SDK is needed for this diagnostic/manual fallback build.

```sh
gradle -p android assembleDebug lint
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n dev.viture.keyboard/.SetupActivity
```

Enable Surface Input in Android input settings, select it, and use the local typing field. Accessibility access is optional and user-enabled. Keep the previous IME available. To recover:

```sh
adb shell ime list -s
# Select a previously installed IME from that list:
adb shell ime set <previous-ime-component>
adb shell am force-stop dev.viture.keyboard
```

CI builds an SDK-free debug APK as `diagnostic-apk` when Android dependencies are reachable. It contains no working optical provider.

## Optional Android native engine

With an installed Linux Android NDK and CMake 3.22.1:

```sh
export ANDROID_NDK_HOME=/path/to/android-sdk/ndk/version
bash tools/build-rust-android.sh
gradle -p android -PnativeEngine=true assembleDebug
```

`NativeEngine` accepts ten calibrated metric fingertips (40 doubles) and returns abstract event lines. It does not start tracking or inject replay events into apps. This build path has not been verified locally.

## Privacy and licensing

Normal operation is offline. The manifest has no Internet permission. No camera capture, diagnostic recording, training, prediction, text logging or persistent hand history is implemented. Camera inventory is displayed locally; the ADB script saves service inventory only when explicitly run. Review it before sharing.

Original code is MIT. Research repositories were inspected, not vendored or copied. Proprietary SDKs remain separately licensed and excluded from Git. See [SDK evidence](docs/SDK.md) and [research](docs/RESEARCH.md). This project is not endorsed by VITURE.
