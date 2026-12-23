# Rnote for Android

An experimental Android port of [Rnote](https://github.com/flxzt/rnote), a
vector-based drawing app for sketching and handwritten notes. It uses the
experimental Android backend of GTK, packaged with
[pixiewood](https://github.com/sp1ritCS/gtk-android-builder).

This repository only builds the Android app. The desktop app, the command line
tool and translations live in the upstream project.

## Differences to the desktop app

- no translations (Android has no system gettext, see `crates/gettext-stub`)
- SVG content is rasterized with `resvg` instead of being drawn by librsvg,
  also when exporting

## Files

The default workspace is the `Documents` folder, and the system file dialogs
start there. Android only lets the app list and read files in it that it created
itself, so documents saved through the Save dialog, or copied there by something
else, can be missing from the workspace browser after a restart. Use Open to get
to them.

`build-aux/android/patches` holds two small fixes to GTK, applied when meson
configures the build. pixiewood fetches the current GTK `main`, so they may need
updating at some point.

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

## License

GPL-3.0-or-later, like Rnote. See `LICENSE` and `AUTHORS`.
