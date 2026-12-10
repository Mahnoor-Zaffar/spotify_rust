# Android shell

The app is server-rendered, so this is not a native port: it is a Tauri 2 WebView
whose only content is a launcher page where you enter the server URL. Everything
after that — pages, playback, server functions — is the same axum app you run
locally.

```
android/
  dist/index.html        launcher: server URL in localStorage, no build step
  src-tauri/             Tauri shell crate (standalone workspace)
    gen/android/         generated Gradle project (committed; rebuildable via `android init`)
```

## Prerequisites

- Android SDK + platform-tools, and NDK (29.0.14033849 used here)
- JDK 21 — Android Studio ships one: `/Applications/Android Studio.app/Contents/jbr/Contents/Home`
- `cargo install tauri-cli --version "^2"`
- Rust targets: `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`

```sh
export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
export ANDROID_HOME="$HOME/Library/Android/sdk"
export NDK_HOME="$ANDROID_HOME/ndk/29.0.14033849"
export PATH="$HOME/.cargo/bin:$PATH"
```

## Build

```sh
cd android
cargo tauri android build --apk --debug --target aarch64   # real phones
cargo tauri android build --apk --debug --target x86_64    # emulator
```

The APK lands at
`src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.
Debug builds are signed with the debug key, so they install directly; a release
build needs a keystore (see the Tauri Android docs) and drops cleartext HTTP.

## Install and run

On a phone with USB debugging: `adb install -r <apk>`. Without USB: copy the APK
over, open it, allow "install unknown apps" for the source.

Start the server so it listens on the network, not just loopback:

```sh
LEPTOS_SITE_ADDR=0.0.0.0:3000 cargo leptos serve
```

Then enter `http://<this-computer's LAN IP>:3000` in the launcher. On the Android
emulator the host is `http://10.0.2.2:3000` instead. Use the launcher's "Change
server" button to point at a deployed instance later.

## Notes

- The shell has no IPC and no plugins; `capabilities/default.json` only grants
  `core:default` for the window.
- Cleartext HTTP is a debug-only convenience (`usesCleartextTraffic` placeholder
  comes from the Tauri template). A release APK requires an `https://` server.
- The generated Gradle project is committed so the APK can be rebuilt without
  re-running `cargo tauri android init`; `android/src-tauri/gen/schemas` and the
  Gradle build directories are ignored.
