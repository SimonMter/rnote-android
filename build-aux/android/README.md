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
