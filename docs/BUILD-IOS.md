# Building for iOS

There is no native iOS port. The practical route is the **web build inside a `WKWebView`**: the game is a canvas and one WebAssembly module, which Safari's engine runs well, and the wrapper is about sixty lines of Swift.

> Status: the web build is tested (see [BUILD-WEB.md](BUILD-WEB.md)). The wrapper below has **not** been built or run by the author, who has no Mac; treat it as a starting point and expect to adjust it.

## What you need

- A Mac with Xcode 15 or newer.
- An Apple developer account to run on a device (free) or to publish (paid).
- The web build: `bash web/build.sh` on any machine, then copy `out/web/` to the Mac.

## Steps

1. In Xcode: **File → New → Project → iOS → App**. Interface: *Storyboard* (or SwiftUI, it does not matter), language: Swift. Name it `HashAtlas`.
2. Drag the `out/web` folder into the project navigator. Choose **Create folder references** (the folder icon turns blue) so the folder structure is kept, and tick the app target.
3. Replace the generated view controller with [`ios/HashAtlas/GameViewController.swift`](../ios/HashAtlas/GameViewController.swift) and make it the root view controller (in `SceneDelegate`, or set the storyboard's initial controller class to `GameViewController`).
4. In the target's **General** tab: lock the orientation to Portrait, and set *Status Bar Style* to hidden if you want the full screen.
5. Run.

## Why a custom URL scheme

A page opened from `file://` cannot `fetch()` its own WebAssembly module. The controller registers a scheme, `atlas://`, and serves the bundled `web` folder through it with the right MIME types. Nothing leaves the device; there is no server.

## Things to check on a device

- **Sound.** iOS only starts audio after a touch; `atlas.js` creates its audio context on the first tap. The narration is Ogg Vorbis, which Safari plays from iOS 17 on in most cases but not reliably before; if the films are silent, convert `vo/*.ogg` to `.m4a` (`ffmpeg -i x.ogg -c:a aac x.m4a`) and change the extension in `atlas.js` (`voiceCmd`).
- **Saves.** `localStorage` inside a `WKWebView` with the default data store persists between launches. Do not use a non-persistent `WKWebsiteDataStore`.
- **Safe areas.** The page uses `viewport-fit=cover`; the game centres a 390-unit-wide column, so notches only cover background.
- **Back gesture.** There is no hardware back button; the game's own on-screen controls are enough, but you may want to map a swipe from the edge to `ha_back` (see how `Escape` is handled in `atlas.js`).

## Alternative: no app at all

Hosted on any https site, the web build can be added to the home screen from Safari (**Share → Add to Home Screen**) and runs full screen. That needs no Mac and no developer account.
