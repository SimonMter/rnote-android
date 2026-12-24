# Rnote for Android

An experimental, unofficial Android port of
[Rnote](https://github.com/flxzt/rnote), a vector-based drawing app for
sketching and taking handwritten notes.

> [!IMPORTANT]
> This port is not made or supported by the Rnote project. Please report
> problems with it [here](https://github.com/SimonMter/rnote-android/issues),
> not upstream.
>
> This port was created with the help of Claude, Anthropic's AI model, which
> wrote the Android changes and tested them mostly on an emulator.

## Status

Experimental. Drawing, saving and opening documents and managing workspaces
work, but testing has mostly been on an x86_64 emulator. Keep copies of notes
you care about.

There are no releases yet, so you have to [build the app](#building) yourself.

Known limitations:

- On phones the interface is scaled down in portrait to fit, so the controls
  are small, and it is cut off in landscape. A tablet is the better fit.
- No translations, the app is English only.
- `.rnote` files show a warning icon in the workspace browser.
- The sidebar stays open after you open a file from it.

## How it works

The app uses the experimental Android backend of GTK 4 and is packaged with
[pixiewood](https://github.com/sp1ritCS/gtk-android-builder).

Compared to the desktop app:

- SVG content is rasterized with `resvg` instead of being drawn by librsvg,
  also when exporting.
- Gettext is replaced by a stub (`crates/gettext-stub`).
- The desktop app, the command line tool and the translations are not part of
  this repository.

`build-aux/android/patches` holds a few changes to GTK, applied when meson
configures the build.

## Files and permissions

The default workspace is the `Documents` folder, and the system file dialogs
start there.

On first start the app asks for the **All files access** permission. Without it,
Android only lets the app see files it created itself, so the workspace browser
misses documents saved through the Save dialog or put there by another app. You
can also grant it later in the system settings of the app. Google Play only
allows this permission for some kinds of apps.

## Building

You need:

- [pixiewood](https://github.com/sp1ritCS/gtk-android-builder) and its
  dependencies (tested with commit `7f3ce36`)
- meson 1.11 or newer
- JDK 17 or newer
- the Android SDK and NDK (tested with NDK r28c)
- Rust 1.89 or newer, with the Android targets:
  `rustup target add aarch64-linux-android x86_64-linux-android`

Then, from the repository root:

```bash
pixiewood prepare -s "$ANDROID_HOME" build-aux/android/pixiewood.xml
pixiewood generate
pixiewood build
```

The first build downloads and compiles GTK and its dependencies, so it takes a
while and several gigabytes of disk space. pixiewood fetches the current GTK
`main`, so a change there can break the build or one of the patches.

The debug APKs end up in `.pixiewood/android/app/build/outputs/apk/debug/`.
Most phones and tablets need the `arm64` one:

```bash
adb install -r .pixiewood/android/app/build/outputs/apk/debug/app-arm64-v8a-debug.apk
```

## Support

If this Android port is useful to you, you can
[buy me a coffee](https://buymeacoffee.com/simonmter).

## Credits and license

Rnote is written by Felix Zwettler and its contributors, see `AUTHORS`. If you
like the app, consider [supporting them](https://rnote.flxzt.net/#support).

This is a modified version of Rnote 0.15.0, changed for Android in December
2026. The git history records the changes.

Licensed under GPL-3.0-or-later, like Rnote. See `LICENSE`.
