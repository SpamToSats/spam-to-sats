# Building for iOS

There is no native iOS port or Xcode project in this repository. There is an experimental controller that hosts the **web build inside a `WKWebView`**: the game remains a canvas and one WebAssembly module.

> Status: the web build has been tested in Chrome (see [BUILD-WEB.md](BUILD-WEB.md)). The iOS wrapper has **not** been compiled or run on a simulator or device. No IPA is provided. Treat it as a starting point and expect to adjust it.

## What you need

- A Mac with Xcode and the iOS SDK for your intended target.
- The signing configuration required by Xcode for the device or distribution method you choose.
- Rust with the `wasm32-unknown-unknown` target to prepare the iOS resources: run `bash ios/build.sh` from the repository root, then copy `out/ios/web/` to the Mac.

The iOS build enables the Rust feature `ios_app`, which implies `no_donations` and excludes the donation address, QR, menu entry and actions from its WebAssembly module. Use `out/ios/web/` for the app bundle. Android is also built with `no_donations`. Only the ordinary `out/web/` build keeps donations; opening it in Safari also keeps them.

The shared web regression suite can check these resources, including the absence of the donation menu:

```sh
node web/test/run.js --ios out/ios/web/hash_atlas.wasm
```

This checks the game and JavaScript host; native rotation and WebKit behavior still require Xcode/device testing.

## Steps

1. In Xcode: **File → New → Project → iOS → App**. Interface: *Storyboard* (or SwiftUI, it does not matter), language: Swift. Name it `SpamToSats`. Set the display name to `Spam to Sats`.
2. Drag the `web` folder from `out/ios/web/` into the project navigator. Choose **Create folder references** (the folder icon turns blue), keep its name **web** and its folder structure, and tick the app target. If the project already bundles the ordinary `out/web/`, replace that reference with this iOS folder.
3. Replace the generated view controller with [`ios/HashAtlas/GameViewController.swift`](../ios/HashAtlas/GameViewController.swift) and make it the root view controller (in `SceneDelegate`, or set the storyboard's initial controller class to `GameViewController`).
4. In the target's **General** tab, enable **Portrait**, **Landscape Left** and **Landscape Right** for iPhone and iPad. Keep the same orientations in `UISupportedInterfaceOrientations` / `UISupportedInterfaceOrientations~ipad` if you edit `Info.plist` directly. The game's Settings menu selects Automatic, Portrait or Landscape; do not force a portrait-only mask in an app or scene delegate. Set *Status Bar Style* to hidden if you want the full screen.
5. Configure signing and the iOS deployment target, then build and test in the simulator and on a device. The steps above have not been verified in Xcode.

## Why a custom URL scheme

The web loader uses `fetch()` for the WebAssembly module. The controller registers `atlas://` to serve the bundled `web` folder with the appropriate MIME types instead of relying on `file://`. This is the intended loading path; its behaviour still needs to be tested in `WKWebView`.

## Things to check on a device

- **Sound.** `atlas.js` creates its audio context on the first tap. The narration files are Ogg Vorbis; test playback on the minimum iOS version you intend to support. If that format is unsupported, convert `vo/*.ogg` to `.m4a` (`ffmpeg -i x.ogg -c:a aac x.m4a`) and change the extension in `atlas.js` (`voiceCmd`).
- **Saves.** The controller uses the default web data store. Verify that `localStorage` on the custom `atlas://` origin survives termination and relaunch, and check export/import file handling. Do not use a non-persistent `WKWebsiteDataStore` for a campaign.
- **Orientation and safe areas.** The web view is constrained to the safe area so notches and the home indicator stay outside the controls. Test Automatic, Portrait and Landscape on both iPhone and iPad, including rotation during a film and after restoring a save. iOS 16+ uses the public scene geometry API; on older systems you may need to turn the device after selecting a mode. iPad multitasking and system orientation restrictions can limit rotation. This native behavior still needs simulator/device verification.
- **Back gesture.** There is no hardware back button; the game's own on-screen controls are enough, but you may want to map a swipe from the edge to `ha_back` (see how `Escape` is handled in `atlas.js`).

## Alternative: no app at all

The hosted HTTPS web build can be opened in Safari without compiling an iOS app. The repository does not include a service worker or an offline PWA installation; adding a home-screen shortcut does not make it an offline native app. Safari and its home-screen mode have not been verified in this revision.
