# Verification status

## Verified locally

- Rust formatting, clippy with warnings denied, and 10 integration tests passed during development.
- Tests cover synthetic five-minute resting-hand sequence, tap/release, low confidence, timeout releases, mouse tap/drag events, invalid plane, coherent movement rejection, pause, simultaneous Shift plus letter and out-of-order timestamps.
- These are synthetic software checks, not five minutes of physical hardware testing.

## Implemented, hardware unverified

- Kotlin manual IME/raw key helper, setup and Camera2 inventory.
- Accessibility cursor, touch click and scroll helper.
- Rust surface projection, baseline recognition and abstract keyboard/mouse events, C ABI and replay tools.
- Optional C JNI/Kotlin wrapper and opt-in NDK build path (not compiled here).

## Build/environment limitation

No JDK, Gradle, Android SDK toolchain or ADB was preinstalled. Android command-line SDK download was reachable; JDK downloads were reset and Gradle downloads failed with reset/HTTP 503. Consequently no successful Android build, lint result, APK or device execution is claimed. CI includes the Android build and APK artifact step but must actually pass before the APK is considered available.

## Release blockers / outstanding

1. Supported VITURE standalone skeletal access and background lifecycle.
2. Android/Rust integration and calibration flow with real metric coordinates.
3. Build and physically verify diagnostic APK; determine camera inventory and permissions.
4. Accurate contact detector including palm motion, occlusion, false taps and drift handling.
5. Full keyboard delivery, shifted symbols, repeat/sticky modifiers and app compatibility tests.
6. Two-finger scrolling recognition, pointer acceleration and Android continued touch drag; document unsupported mouse semantics.
7. Overlay registration and optional looking-down view.
8. Broader synthetic and recorded test suite, opt-in skeletal recording with password safeguards.
9. Measure actual tracking rate, latency, CPU/memory/thermal/power, false positives, missed input, CER and WPM. No performance target is claimed achieved.

Do not treat this initial implementation as a complete or reliable travel input product.
