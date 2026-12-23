# Android port (experimental, work in progress)

Uses the experimental Android backend of GTK, packaged with
[pixiewood](https://github.com/sp1ritCS/gtk-android-builder).

## Differences to the desktop build

- no translations (Android has no system gettext, see `crates/gettext-stub`)
- SVG content is rasterized with `resvg` instead of being drawn by librsvg,
  also when exporting

## Requirements

pixiewood and its dependencies, meson >= 1.11, a JDK, the Android SDK and NDK,
and Rust with the targets `x86_64-linux-android` / `aarch64-linux-android`.

## Building

From the repository root:

```bash
pixiewood prepare -s "$ANDROID_HOME" build-aux/android/pixiewood.xml
pixiewood generate
pixiewood build
```

The debug APKs end up in `.pixiewood/android/app/build/outputs/apk/debug/`.
Most phones and tablets need `app-arm64-v8a-debug.apk`:

```bash
adb install -r .pixiewood/android/app/build/outputs/apk/debug/app-arm64-v8a-debug.apk
```

## Status

Tested on an x86_64 emulator (Android 16) with the cairo software renderer:

- works: start, drawing with a finger ("Draw With Touch Input"), panning,
  saving a document through the system file picker and opening it again

Not tested:

- a real device, and the arm64 build at all (it compiles)
- the GPU renderer (EGL does not initialize on the emulator)
- a real stylus, including pressure
- export, PDF and image import, pen sounds, autosave
- the desktop build after these changes

Known issues:

- the window needs about 530dp of width and is cut off on narrow phones
- the save dialog does not suggest a file name
- toggling "Draw With Touch Input" may only take effect after a restart
- the workspace browser only shows the app's own data folder; use Open and
  Save As for files elsewhere
