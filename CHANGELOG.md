# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.0.20] - 2026-12-29

### Fixed
- **Background music playback reliability across Android, Web, iOS, and Desktop**:
  - **Android / Google Play (`.aab` & `.apk`)**: Kept `assets/media/music.m4a` uncompressed in `BundleConfig.json` (`bundle.sh`) and `aapt` (`build.sh`), added a cache-file fallback if an asset is compressed, fixed permanent `AUDIOFOCUS_LOSS` leaving `focusDucked` wedged and silencing music/narration, and added automatic retry backoff on transient `MediaPlayer` errors.
  - **Web & iOS (`WKWebView` / Safari)**: Switched background music to gapless Web Audio (`AudioBufferSourceNode`) with `<audio>` fallback so music starts reliably after long cinematics or offline catch-up without `NotAllowedError`, preserves playback position across tab switches/cinematics, resumes iOS `'interrupted'` `AudioContext` states, retries transient network failures, and supports HTTP `Range` (`206 Partial Content`) in `BundleSchemeHandler` plus `music.m4a` embedding in `--complete` single-file HTML builds.
  - **Desktop (Linux & Windows)**: Added automatic audio device reconnection every ~2 seconds if headphones/Bluetooth disconnect or PipeWire/PulseAudio/WinMM restarts mid-session.

## [1.0.19] - 2026-12-25

### Changed
- **Removed manual overclock thermal cooldown**: Tapping continuously on mainnet chapters no longer resets overclock to `0%` or triggers the 5-second thermal protection lockout. Overclock and the thermal turbo boost cap cleanly at their maximum so you can tap freely.

## [1.0.18] - 2026-12-23

### Changed
- **UI/UX polish (interface-only, zero gameplay changes)**:
  - Fixed Developer Tools text overlapping the lower rows in **Settings**.
  - Fixed Android/Web Back navigation on active modals (`luck_modal`, `node_box`, and `halving_card`) and preserved modal scroll position when tapping controls inside scrollable modals on compact landscape screens, while allowing portrait modals to scroll on short viewports.
  - Tightened Milestone and Randomness result-modal vertical spacing so full bilingual explanations display cleanly without truncation.
  - Improved legibility and touch comfort across the Mine header maturing badge, wrapped blocked-goal hints, fault status bar, race telemetry rows, notice banners, Settings section headers, and action buttons in Rigs, Research, Merged Mining, Network, and Voices, plus updated the **More → Questions** tile counter.

## [1.0.17] - 2026-12-22

### Changed
- **Active unlucky-streak randomness popups (+2% hash rate each)**: The 3 memorylessness/randomness questions now trigger one at a time as modal popups during active play from Chapter 10 (`pools`) onwards whenever you hit an unlucky streak (`200%` expected wait or `50` consecutive missed blocks in Solo, `300%` expected pool wait in Proportional/TIDES pools, or a `410%`–`460%` slow-block drought, calibrated to ~1 hour of active play per trigger at `×10`). Each question answered right on its try awards a permanent **+2% hash-rate bonus** (up to **+6%** total) and remains reviewable under **More → Questions**.

## [1.0.16] - 2026-12-22

### Added
- **Pace-scaled per-block fees**: Per-block transaction fees now scale with the live expected block interval relative to the 10-minute target (`0.5×`–`2.5×`), keeping each epoch's transaction-fee inflow per simulated second consistent while slower blocks pack more waiting transactions and fee pressure into every block until difficulty retargets.
- **Fee-accumulation context in difficulty-drop popups**: Updated the bilingual milestone cards for `capitulation2011` (`#151,200`), `chinaban` (`#689,472`), and `storm` (`#935,424`) to explain how slower blocks accumulate more transactions and fees per block before the downward difficulty adjustment.

## [1.0.15] - 2026-12-22

### Added
- **+2% permanent hash-rate bonus**: Answering all 3 memorylessness/randomness questions in the `pools` chapter now grants a permanent **+2% hash-rate bonus**, with updated UI text in **More → Goals** and a toast notification upon completion.

## [1.0.14] - 2026-12-22

### Added
- **Memorylessness & gambler's fallacy quizzes (`pools` chapter)**: Added 3 bilingual (ES/EN) checkpoint questions covering the 2-hour block wait, a solo miner's unlucky streak (suggested by Bitcointalk user `flapduck`), and 5 consecutive blocks in 3 minutes, plus an in-game solo unlucky-streak reminder pointing players to the chapter quiz under **More → Goals**.
- **Historical post-retarget hashrate drops & live retarget ETA**: Added 6 historical miner-shutoff events at real retarget boundaries (`crash2011` in Era 11, `covid2020` and `sichuan2020` in Era 17, `china1` and `china2` in Era 18, and `storm2026` in Era 20; inspired by Bitcointalk user `BattleDog`) with gradual post-retarget recovery. Blocks slow down and the estimated time to the next difficulty adjustment stretches live in the Mine monitor and wide overview.
- **New real-block milestone popups**: Added `capitulation2011` (block `#151,200`, Oct 31, 2011, `−18.03%`) and `chinaban` (block `#689,472`, Jul 3, 2021, `−27.94%`) with verified `mempool.space` links, reviewable anytime under **More → Timeline** and **More → Questions**.

## [1.0.13] - 2026-12-10
- Background music, with its own switch in Settings.

## [1.0.12] - 2026-12-10
- Fingertip-sized touch targets, readable grey text, narration 1 dB lower.

## [1.0.11] - 2026-12-09
- Bilingual Qwen3-TTS Opus narration and Era 0 hash readout.

## [1.0.8] - 2026-12-07
- Keyboard and screen-reader access to every on-screen control.

## [1.0.7] - 2026-12-07
- Proof-of-work mining and offline progress.

## [1.0.6] - 2026-12-06
- Bounded auxiliary mining.

## [1.0.5] - 2026-12-06
- Independent auxiliary mining.

## [1.0.1] - 2026-12-06
- Responsive layout, orientation controls, and quiz fixes.

## [1.0.0] - 2026-12-06
- Initial Spam to Sats release.
