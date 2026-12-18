# Research and reuse decisions — 2026-12-18

All five requested repositories were downloaded as source archives from GitHub codeload after git clone requests returned HTTP 503. Source inspection is an initial comparison, not a claim that each project's full codebase has been audited. No code or models from these projects were copied.

| Project | Source inspected / useful approach | License and decision |
|---|---|---|
| [inKey](https://github.com/Mr-vero/inKey) | `TapDetector.kt`, `HandTracker.kt`, `OneEuroFilter.kt`, `WordPredictor.kt`, calibration-related files. Palm-relative dip, velocity smoothing, abrupt-stop detection, cooldown and rearm. MediaPipe live stream with two hands. Statistical word priors. | MIT, Irvan Smith 2026. Strong reference for later reuse with attribution. Keep new metric Rust engine because this source uses image/view coordinates and hand-wide cooldown can suppress chords. Literal code/password input must not rely on word priors. Full InputEngine/KeyboardView and training audit remains pending. |
| [HandTrackingPack-HapticFeedback](https://github.com/jorgejgnz/HandTrackingPack-HapticFeedback) | Unity interaction scripts including `ScrollableSurface.cs`; physical/virtual interaction architecture. | Root MIT, jormaje 2020, with separately licensed bundled Oculus components. Do not copy whole assets package. Full piano/alignment contact audit pending. |
| [GestureControl](https://github.com/Serg1o2/GestureControl) | `PointerEngine.kt`, `OneEuroFilter.kt`, `CalibrationCapture.kt`: tracking guard, pose-gated pointer/scroll modes, stable averaged fingertip calibration. | Redistribution license not established in initial inventory; no reuse. Good architectural reference, not proof of physical mouse injection. |
| [RealHandsFree](https://github.com/YazanAesmael/RealHandsFree) | `HandsFreeAccessibilityService.kt`, tracking manager and cursor overlay: lifecycle-owned CameraX, accessibility overlay, dispatchGesture clicks/scroll. | No root license established; no reuse. Service architecture useful, but does not prove background capture works on Neckband. |
| [0Keys](https://github.com/lilithCode/0Keys) | `helper_keyboard.py`, `helper_air.py`, `helper_audio.py`: keyboard mapping, pinch air clicking and microphone tap detection. | No root license established; no reuse. Microphone tap collection is a poor default for this privacy/offline-noise-sensitive use case. |

[TouchInsight, UIST 2024](https://static.siplab.org/papers/uist2024-touchinsight.pdf) uses learned contact timing/finger/location estimation with spatial uncertainty and probabilistic decoding. This motivates separating contact inference from key decoding. We have not reproduced its model or results; no weight/data license has been established. A literal input path needs contact accuracy without language-model corrections. Our initial deterministic detector is substantially simpler and has no demonstrated physical accuracy.

[MediaPipe](https://ai.google.dev/edge/mediapipe/solutions/vision/hand_landmarker/android) is a fallback candidate, not a camera access mechanism. A monocular model's hand-relative world landmarks do not automatically locate two hands and a table in a common metric frame. Need camera access, model licensing, offline packaging and calibration before use.

[Unity XR Hands](https://docs.unity3d.com/Packages/com.unity.xr.hands@1.5/manual/index.html) supplies joint abstractions, not a universal background hand service. [OpenXR hand tracking](https://registry.khronos.org/OpenXR/specs/1.1-khr/html/xrspec.html#XR_EXT_hand_tracking) likewise requires a runtime that supports the extension; no VITURE runtime compatibility is asserted.

[Monado Mercury](https://monado.freedesktop.org/handtracking) is an open tracking implementation using calibrated optical cameras and inference; its documented hardware does not establish Neckband support. It is more integration and compute work than reusing the existing vendor pipeline.

[OpenCV ArUco](https://docs.opencv.org/4.13.0/d5/dae/tutorial_aruco_detection.html) can anchor a moving tray using a visible known-size marker and calibrated camera. It cannot resolve fingertip occlusion or create camera permission. Optional marker mat generation and pose integration remain pending.

[Ultraleap tabletop examples](https://docs.ultraleap.com/xr-and-tabletop/tabletop/index.html) illustrate surface-aligned interactions but require their supported camera ecosystem, contrary to the no-extra-hardware target. Meta's Surface Keyboard with Touchpad is an interaction reference, not an Android API or reusable implementation; the linked product report has not been independently validated in this initial pass.

Additional GitLab and academic source/license evaluation, temporal classifier datasets and robust occlusion comparison remain outstanding. Avoid treating preliminary research as a finished survey.
