# Hardware checks

1. Build debug APK using README commands; install via ADB and open SetupActivity. Record Neckband Android version and glasses/firmware versions manually. Do not publish device identifiers.
2. Use Camera2 inventory with glasses connected, then disconnected. Enumeration does not prove that a camera can open or that it supplies skeletal tracking. The app never silently starts capture.
3. Optional: run `bash tools/diagnose.sh /tmp/camera-inventory.txt`. This explicit action records local camera service metadata, not video, screenshots, logcat or typing. Review for device identifiers before sharing.
4. Enable/select IME, verify local manual typing, switch to another text editor and verify literal insertion. Test terminal shortcuts separately; note app-specific failures. Test pause and restore the previous keyboard.
5. With VITURE-supported acquisition available, validate two hands and all ten tips, coordinates/units, sample timestamps and validity. Test rest, taps, chords, finger occlusion and hands leaving coverage. Do not infer confidence from a tracked flag.
6. Switch app focus while tracking, turn screen off/on, open/close IME and interact with SpaceWalker. Verify no unsupported ownership contention and immediate release on loss or pause.
7. Calibrate on a real desk/tray with an upward surface normal; test looking ahead and down. Check posture shifts and tray movement before input delivery is armed. Do not claim support without a physical surface.
8. Test index tap, double tap, hold/drag, right/middle abstract events, scrolling and mode changes. Android touch fallback has different semantics from a physical mouse.
9. Run five-minute physical resting-hand test and count unintended contacts; then labeled taps and representative code/prose. Report missed taps, false taps, CER, WPM, median and tail latency. Do not record passwords or professional text.

The current diagnostic APK source cannot collect VITURE skeletal samples. These latter tests depend on resolving the supported SDK path first.
