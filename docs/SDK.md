# SDK evidence and access gate — 2026-12-18

Evidence is from the actual supplied archives, extracted outside the repository. Online documentation may describe a different version.

## Confirmed observations versus unknowns

User physically confirmed that Luma Ultra + Pro Neckband detects hands at laptop keyboard height while looking forward. This establishes sufficient coverage in at least some conditions. It does not identify the camera or establish individual fingertip precision, ten-finger visibility, third-party access or background service support.

## Supplied Android Glasses SDK

Archive includes C headers, arm64/armv7 libraries, a demo APK and nested demo source archive. Public headers cover device/head pose/control and camera streaming. No skeletal hand API was found in the public header set. `viture_camera_provider.h` exposes camera creation and streaming; this is not evidence that the dedicated Neckband gesture camera is exposed through Camera2. Camera selection arguments identify devices; do not infer a Neckband tracking-camera switch.

The November 2026 license permits separately distributed language wrappers in section 2.4, subject to stated restrictions; SDK binaries/headers are not included here. SDK usage reporting is opt-in according to license section 8; no reporting credentials are configured by this project. This is evidence about the supplied SDK, not an audit of Neckband firmware telemetry.

## Supplied Unity SDK 0.9.0

Package requires Unity 6000.0 and depends on XR Management 4.5.1, XR Hands 1.5.1, Interaction Toolkit 3.0.5. Runtime includes `VitureUnityXR.aar`, managed subsystems and native interop declarations.

Relevant source locations inside `com.viture.xr`:

- `Runtime/NativeApi/HandTracking.cs`: native start, stop and `VitureUnityXR_HandTracking_ReadData`.
- `Runtime/HandTracking/VitureHandTrackingData.cs`: 374 floats, two 187-float hand blocks; mapped fingertip IDs 0–4; wrist 5, articulated finger joints and palm 20.
- `Runtime/HandTracking/VitureHandSubsystem.cs`: per-hand tracked flag, 26 seven-float pose slots, distinct 3DoF and 6DoF coordinate conversions, pose validity flags and filtering.
- `Runtime/NativeApi/System.cs`: monotonic time utility, but hand payload does not expose an explicit sample timestamp in the inspected managed reader.
- `Runtime/VitureLoader.cs`: Unity subsystem lifecycle. Native start/read alone is not proof of standalone initialization support.

Both-hand payload storage and all fingertip IDs exist. Runtime simultaneous visibility, precision and refresh rate require physical measurement. No per-joint confidence or velocity is surfaced in the inspected hand payload reader. Missing confidence must remain unknown, not invented numeric certainty. Receipt time is not acquisition time.

The native functions are **internal Unity interop**, not a confirmed public Android ABI. We do not call private services, reverse engineer binaries or bypass restrictions. The September 2025 Unity license is distinct from the November 2026 Android license; do not apply the Android wrapper grant to Unity automatically. No Unity source or binaries are redistributed.

## Supported access investigation priorities

1. Ask VITURE for a documented Pro Neckband skeletal interface and service lifecycle; determine if existing tracking can be subscribed to while other apps have focus.
2. Ask whether the exposed Unity hand-read functionality has a supported standalone native SDK, initialization contract, redistribution/wrapper grant, timestamps, coordinate units, joint validity and camera provenance.
3. On hardware, inventory Camera2 and test supported camera opening only after explicit user camera permission; inventory alone does not prove access or camera identity.
4. Verify ten fingers, foreground/background transitions and contention with SpaceWalker. Do not disable system components or seize camera ownership to force success.
5. Only if skeletal access cannot satisfy the requirement, consider documented camera acquisition and local MediaPipe. No fallback CV pipeline is implemented yet.

## Compatibility matrix

| Capability | Evidence/status |
|---|---|
| Hands at tabletop height while looking forward | User-confirmed on Luma Ultra + Pro Neckband |
| Which camera supplies hands | Unknown |
| Unity skeletal payload, two hand slots | Confirmed in supplied source |
| Native Android skeletal API in Glasses SDK headers | Not found |
| Supported standalone Unity native lifecycle | Unconfirmed |
| Third-party tracking with another app focused | Unconfirmed |
| Camera2 availability/permission/conflicts | Requires diagnostic APK on device |
| Camera selection for skeletal provider | No exposed selector found in inspected interop |
| Ten-finger positional accuracy, occlusion robustness, rate | Unmeasured |
| SpaceWalker concurrency and offline vendor behavior | Unmeasured |

Primary documentation: [Unity](https://www.viture.com/en-US/developer/unity-sdk/unity), [Glasses](https://www.viture.com/developer/glasses-sdk/glasses), [Neckband](https://www.viture.com/academy/neckband/pro).

Run `python3 tools/inspect_sdk.py /path/to/android.zip /path/to/unity.zip` for archive hashes and API location inventory. Keep SDK archives outside the repo or in ignored `sdk/`; no build currently links them.
