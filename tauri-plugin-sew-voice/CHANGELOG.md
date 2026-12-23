# Changelog

## 0.9.12 (2026-12-23, Sew 0.11.12)

### Changed

- On macOS 14 and later, `screen` without `source` (the system picker) no longer asks for the
  Screen Recording permission (through sew-call-client's `open_screen`). A share with a listed
  `source` asks for it as before.
- `video_devices`' `permission.screen` still reports the OS's Screen Recording state, which is
  what listed sources need. Its documentation (`wire::VideoPermissions::screen`,
  `wire::PermissionState::Prompt`, the README and the native voice SDK guide) now says that on
  macOS 14 and later a picker share needs no permission, so `prompt` or `denied` there doesn't
  stop one. The values and payloads are unchanged.
- `wire::reason::DEVICE_QUOTA_EXCEEDED`'s documentation, and the native voice SDK guide, say
  that only older Sew servers end a call `device_quota_exceeded`; current servers have no
  per-account device limit. The code and its handling are unchanged.

### Dependencies

- Requires sew-call-client 0.9.12 and sew-proto 0.11.12.

## 0.9.11 (2026-12-16, Sew 0.11.11)

No change to this crate's own API or behaviour.

### Dependencies

- Requires sew-call-client 0.9.11 and sew-proto 0.11.11.

## 0.9.10 (2026-12-13, Sew 0.11.10)

No change to this crate's own API or behaviour.

### Dependencies

- Requires sew-call-client 0.9.10 and sew-proto 0.11.10.

## 0.9.9 (2026-12-12, Sew 0.11.9)

No change to this crate's own API or behaviour.

### Dependencies

- Requires sew-call-client 0.9.9 and sew-proto 0.11.9.

## 0.9.8 (2026-12-08, Sew 0.11.8)

### Changed

- The documentation of `wire::reason::DEVICE_QUOTA_EXCEEDED`, and its `cause` under
  `ended.key_reasons` in `contracts/native-voice-contract.json`, name a third remedy: the
  person can end one of their own device sessions (`tauri-plugin-sew-app`'s `revoke_device`),
  which frees a call device at once. The reasons and payloads are unchanged.

### Dependencies

- Requires sew-call-client 0.9.8 and sew-proto 0.11.8.

## 0.9.7 (2026-11-28, Sew 0.11.7)

Additive: a new end reason and `errors` code, and a new list in the contract file.

### Added

- The end reason and `errors` code `device_quota_exceeded` (`wire::reason::DEVICE_QUOTA_EXCEEDED`),
  from sew-call-client's `EndReason::DeviceQuotaExceeded`: Sew refused to enrol this device
  because the account has too many call devices. Show the person that, and that an admin can
  clear old devices, or that signing out on another device frees one. Before this, such a call
  ended `e2ee_refused`.
- `contracts/native-voice-contract.json` lists it under `ended.key_reasons`.

### Dependencies

- Requires sew-call-client 0.9.7 and sew-proto 0.11.7.

## 0.9.6 (2026-11-25, Sew 0.11.6)

Additive: new `NativeVideoEvent` variants on macOS and iOS (the enum was already open to
additions); the commands, the contract files and other targets are unchanged.

### Added

- A self-view straight from the camera on macOS and iOS (feature `video`): the self-view
  native sink (`local:camera`) also passes on `NativeVideoEvent::PreviewReady`, with the camera
  source's own `ApplePreview` (kessel-video's handle on its `AVCaptureSession`) for an
  `AVCaptureVideoPreviewLayer` on that session, and `NativeVideoEvent::PreviewGone` when that
  source goes, in the order sew-call-client's camera tap gives them. A sink opened while such
  a source is live gets its `PreviewReady` right after the first `SelfView`. Neither is ever
  dropped or merged, while the frames still skip to the newest for a slow consumer. The host
  makes the layer with `new_preview_layer` on the main thread, mirrors it for a front camera,
  and removes or hides it on `PreviewGone`. Frames keep coming as before.

### Dependencies

- Requires kessel-video 0.1.9 (the dev-dependency of its tests).
- Requires sew-call-client 0.9.6 and sew-proto 0.11.6.

## 0.9.5 (2026-11-25, Sew 0.11.5)

No change to this crate's own API or behaviour. It moves to sew-call-client 0.9.5
(dependency updates only; see its CHANGELOG).

### Dependencies

- Requires sew-call-client 0.9.5 and sew-proto 0.11.5.

## 0.9.4 (2026-11-22, Sew 0.11.4)

No change to this crate's own API or behaviour. It moves to sew-call-client 0.9.4, whose
call engine no longer wakes over and over on one core while a re-join after a lost
connection waits for its answer, or while a video layer waits to start again (see its
CHANGELOG).

### Dependencies

- Requires sew-call-client 0.9.4 and sew-proto 0.11.4.

## 0.9.3 (2026-11-21, Sew 0.11.3)

Additive: a native self-view sink, one more payload variant and one more event variant (both
enums were already open to additions), the processing thread's scheduling on `VoiceControl`,
re-exported types, provided engine methods, new optional fields in the `noise_removal` state
and an opt-in measurement feature; the commands and the contract files are unchanged.

### Added

- A native self-view sink: `VoiceControl::open_native_sink` with
  `NativeSinkTarget::Track("local:camera")` hands the host this device's own camera for a native
  self-view tile, straight from the camera: no encode, no decode, no copy and nothing over the
  webview bridge, so the encoder, the bridge and the webview's decoder are not in between. On
  macOS and iOS each frame is the camera's own `CVPixelBuffer`
  (`NativePayload::apple_pixel_buffer`); on Android and desktop it is CPU planes. Frames come
  upright and never mirrored, each with the camera's facing (`CameraFrame::mirror` says when to
  mirror the view), so a camera switch lands on the right frame.
- Feature `noise-probe` (measurement builds only; never in `default`): a probed call, for
  telling how fast the OS runs the audio pipeline's processing thread apart from how much work
  noise removal is. `VoiceControl::arm_noise_probe` has the next call's stage probed,
  `VoiceControl::noise_probe_report` answers its figures as JSON (sew-call-client's
  `noise_probe::NoiseProbeReport`, schema `sew-noise-probe/2`, with the call's `phase`,
  `letter` and `dsp_sched`) and `VoiceControl::noise_probe_reference` runs the probe's
  calibration loops on a thread of its own. A probed call is one phase, set before the call
  with `set_dsp_sched` (`NoiseProbePhase`, re-exported: `NoiseProbePhase::sched` gives each
  phase's setting). The same on `VoiceService`, and three provided `VoiceEngine` methods
  (refused, or `None`, by default). No plugin command and no permission: an app wraps them in
  commands of its own. With the feature, on macOS and iOS the crate makes two more Apple
  system calls in `unsafe`: `pthread_cpu_number_np` for the thread's core number and
  `pthread_set_qos_class_self_np` for the reference thread's QoS class. The first is linked
  strongly, so a probe build needs iOS 14.2 or macOS 11 or later.
- `VoiceControl::set_dsp_sched` and `dsp_sched` (also on `VoiceService`, and two provided
  `VoiceEngine` methods, refused or `None` by default): what the audio pipeline's processing
  thread asks the OS for in the calls that start after it is set. `DspSched`, `DspSchedMode`,
  `DspSchedError` and `DspSchedFallback` are sew-call-client's `CaptureDspSched` types under
  the plugin's names. Refused figures answer `invalid_args`. No plugin command: an app that
  wants it in its settings wraps it in a command of its own. The `noise_removal` state and
  event carry sew-call-client's new `capture_stage_dsp_sched_*` and `capture_stage_dsp_*`
  fields (absent while unset).
- `NativePayload::Camera(CameraFrame)` (the frame, its `facing` and `rotation`) and
  `NativeVideoEvent::SelfView { feed }` (`CameraFeed`: `live`, `paused`, `off`), first when the
  sink opens and again on each change. `CameraFeed` and `CameraFrame` are re-exported in
  `native`.
- The self-view sink needs no call: it shows the camera whenever it is open (the pre-join
  `preview`, or `camera {on}` in a call, through camera switches, the background pause and the
  camera's reopen), and never opens the camera itself. A consumer slower than the camera gets
  the newest frame and skips the ones in between; the camera and its encoders never wait for
  it. The webview's `local:camera` sink is unchanged, and both can be open at once.
- `VoiceEngine::camera_tap` (defaulted: an engine without it refuses the self-view sink with
  `video_unsupported`), and the fake engine's `camera_frame`, `camera_feed` and `camera_taps`
  for tests.

### Deprecated

- `VoiceControl::set_noise_probe_phase` and `VoiceService::set_noise_probe_phase` (feature
  `noise-probe`), deprecated as they are added: they only label blocks. The scheduling is set
  before the call with `set_dsp_sched`.

### Changed

- `open_native_sink` on `local:camera` opens the self-view sink instead of answering
  `unknown_track`. `local:screen` and this device's own tracks are still refused with
  `unknown_track` (`detail.self_view: true`).

### Fixed

- The real engine now passes the person's Record and Stop, and their answers to the
  recording notice, to the host's own provider (the `JoinProvider` given to the plugin). Before,
  the engine's wrapper around that provider passed on only the join, so Record, Stop and the
  answers came back `recording_unsupported` or `consent_unsupported` and never reached the
  host.

### Dependencies

- Requires sew-call-client 0.9.3 (for `VideoCapture::camera_tap`, the `CaptureDspSched`
  types and, with `noise-probe`, its `noise_probe` module) and sew-proto 0.11.3.

## 0.9.2 (2026-11-20, Sew 0.11.2)

Additive: a new optional field in the `noise_removal` state, event and answer, and one more
re-exported enum; no other change to the API, the commands or their JSON.

### Added

- The `noise_removal` state, event and answer carry `capture_stage_dsp_scheduling`
  (`workgroup`, `time_constraint`, `qos`, `none`; `CaptureDspScheduling` in Rust, re-exported):
  how the OS schedules the audio pipeline's processing thread, the thread noise removal runs
  on, for a call's log. On macOS and iOS that thread now asks the OS for real-time scheduling;
  the field says what was granted. Elsewhere it keeps the OS's default (`none`). Absent while
  unset, so a host that does not read it is unaffected.

### Fixed

- A camera that stayed paused with `{camera: "paused", reason: "background"}` after the app
  came back to the front now resumes: the app's return through `VoiceControl::app_scene` is
  enough. The camera runs again as soon as its frames come back, even if the OS never says
  its own background pause is over, and a camera still held that way a few seconds after the
  return opens again by itself (the same device, the publication kept); `local_video` then
  says `on`. Nothing changes while the app is in the background.
- After the app's return (`VoiceControl::app_scene` with `Foreground`), a background still
  reported by the video backend a few seconds later is taken as over, since its own
  foreground was lost; the webview sinks and the camera resume. The backend's next
  background still counts.

### Dependencies

- Requires sew-call-client 0.9.2 (for `VideoBridge::reopen_held_camera` and
  `CaptureDspScheduling`) and sew-proto 0.11.2.

## 0.9.1 (2026-11-20, Sew 0.11.1)

Additive: new optional fields in the `noise_removal` state, event and answer; no other
change to the API, the commands or their JSON.

### Added

- The `noise_removal` state carries the audio pipeline's own grace window for the noise
  removal stage, for a call's log: `capture_stage_grace`, `capture_stage_grace_blocks`,
  `capture_stage_grace_over_budget` and `capture_stage_last_transient` (`call_start`,
  `audio_session_activated`, `route_change`, `camera_start`, `app_scene_change`, `other`;
  `CaptureTransient` in Rust), and how it times the stage: `capture_stage_clock`
  (`thread_cpu`, `wall`; `CaptureStageClock` in Rust), `capture_stage_max_wall_us`,
  `capture_stage_preempted_over_budget` and `capture_stage_starved`. Each is absent while
  unset, so older readers are unaffected.
- The `noise_removal` state and event carry, where DeepFilterNet3 is in play during a call:
  `dfn3_state` (`"idle"`, `"warming"`, `"running"`, `"stepped_down"`, `"retired"`),
  `retry_in_ms` while it is stepped down, `grace_step_downs`, and `slowest_block_cpu_us`,
  `p99_block_us` and `p99_block_cpu_us` beside `slowest_block_us`. Each is absent while unset;
  a host that does not read them is unaffected. `step_down_reason` may be `"starved"`. From
  sew-call-client, `NoiseDfn3State`, `CaptureTransient` and `CaptureStageClock` are
  re-exported.

### Changed

- Through sew-call-client, noise removal keeps running through a call's busy moments: the
  call's start, the camera starting or switching, and the app's scene
  (`VoiceControl::app_scene`, Tauri's resumed and focus events) reach the audio pipeline,
  which holds its timing rule for the stage back then. A fault still bypasses the stage at
  once. The pipeline also times the stage on the processing thread's CPU time where the
  platform has it, so time the device spends on other threads does not count against it.
- Noise removal keeps DeepFilterNet3 through busy moments elsewhere in the app (a camera
  starting, for example): the stage judges the audio thread's CPU time where the platform has
  a clock for it. See sew-call-client's CHANGELOG.

### Dependencies

- Requires sew-call-client 0.9.1 and sew-proto 0.11.1.

## 0.9.0 (2026-11-19, Sew 0.11.0)

### Breaking

- **`CallState`, `Participant`, `JoinArgs` and `VideoCaps` are `#[non_exhaustive]`**, so later
  states and fields are not breaking changes for Rust hosts. The JSON the webview sends and
  receives does not change.
  - A `match` on `CallState` outside this crate needs a wildcard arm (`CallState::is_live`
    still answers for every state).
  - `JoinArgs::new(target, room)` (`muted` and `deafened` unset), with `with_muted` and
    `with_deafened`.
  - `JoinArgs::with_deafened(true)` also sets `muted` to `Some(true)` (a deafened join is
    muted); `with_deafened(false)` leaves `muted` as it is.
  - `Participant::new(member_id)`: not this device's member and every flag `false`; set the
    flags on the result.
  - `VideoCaps::new()` or `VideoCaps::default()`: everything off, backend `null`.
- Through sew-call-client, `JoinRequest` is `#[non_exhaustive]`: a host's `JoinProvider` tests
  build it with `JoinRequest::new(target, room)` and its `with_*` setters. See
  sew-call-client's CHANGELOG.

### Dependencies

- Requires sew-call-client 0.9.0 and sew-proto 0.11.0.

## 0.8.4 (2026-11-19, Sew 0.10.6)

Additive: one new field in the `recording` event; no other change to the API, the commands
or their JSON.

### Added

- **How long the audio is kept.** `RecordingInfo.audio_keep_days` (the `recording` event and
  the `state` command's `recording`): how many days Sew keeps the recording's audio, by the
  room's policy (`"audio_keep_days": 30`; 0 means the audio is deleted once the transcript is
  final). Sent with every recording, also after the person answered and `consent_prompt` is
  gone, so the call can still say how long the audio is kept. While a held join waits for an
  auto-record room's recording (`recording_id` `auto`) it is the notice's. Absent only from
  an older plugin; a host reads its absence as "unknown", never as 0. `RecordingInfo` is
  `#[non_exhaustive]`, so the field is additive. `contracts/native-voice-contract.json` and
  `contracts/sew-native-voice-listener.json` show it.

### Dependencies

- Through sew-call-client, updates the WebRTC dependencies (`sew-str0m` 0.25.6); see
  sew-call-client's CHANGELOG.
- Requires sew-call-client 0.8.4 (`CallRecording.audio_keep_days`) and sew-proto 0.10.6.

## 0.8.3 (2026-11-18, Sew 0.10.5)

Additive: one new optional field in the `recording` event; no other change to the API, the
commands or their JSON.

### Added

- **The recording's real start time.** `RecordingInfo.started_at` (the `recording` event and
  the `state` command's `recording`): when the recording started, by Sew's clock, as RFC 3339
  in UTC with milliseconds (`"started_at": "2026-11-02T09:58:00.000Z"`). Someone who joins a
  call already being recorded shows the recording's running time from it instead of from
  their own join. Absent while a held join waits and Sew has sent no recording yet (an
  auto-record room's first join, `recording_id` `auto`); a host reads its absence as
  "unknown". `RecordingInfo` is `#[non_exhaustive]`, so the field is additive.

### Documentation

- The JSON contracts move from `tests/` to `contracts/` in the package:
  `contracts/native-voice-contract.json`, `contracts/native-voice-details.json` and
  `contracts/sew-native-voice-listener.json`. The tests read them from there.
  `native-voice-details.json` and `sew-native-voice-listener.json` are unchanged;
  `native-voice-contract.json` gains `started_at` in the `recording` event's granted and
  withdrawn examples and in the recording-controls granted payload, and a sentence on it in the
  `recording` event's description.
- The README lists every command with its permission set and a one-line description, has a
  capability file example (`src-tauri/capabilities/default.json`), and says what the "K2" and
  "Sew version" labels mean.
- "Shipping DeepFilterNet3 in your app" gives the release asset's download URL
  (`sew-dfn3-<sew-version>.tar.gz` on Alakazam-211/sew-releases), this release's URL and
  sha256, and a fetch-and-check example; the dependency line names the real version.
- Links to the native voice SDK guide, the contracts and sew-call-client's documentation are
  absolute, so they work on crates.io and docs.rs.
- An older entry no longer tells a host to add a `[patch]` row for kessel-audio: every
  dependency comes from crates.io. Plain wording throughout.

### Dependencies

- Requires sew-call-client 0.8.3 (`CallRecording.started_at`) and sew-proto 0.10.5.

## 0.8.2 (2026-11-17, Sew 0.10.4)

- Published on crates.io, with `sew-call-client` and every crate they depend on: a dependency
  line is all it needs (README.md).

### Dependencies

- Requires sew-call-client 0.8.2 and sew-proto 0.10.4; kessel-video (tests) is locked at 0.1.8.
- Through sew-call-client, updates the WebRTC dependencies (`sew-str0m` 0.25.5,
  `sew-str0m-is` 0.12.3); see sew-call-client's CHANGELOG.

### Added

- The `noise_removal` state and event carry the noise removal stage's timing for a call's log
  (sew-call-client's fields): `step_down_reason` (`slow_block`, `slow_window`, `heavy`,
  `fault`, `forced`), `last_step_down_ms_ago`, `slowest_block_us`, `blocks_over_budget`,
  `in_grace`, `capture_stage_strikes`, `capture_stage_bypassed` and `capture_stage_p99_us`.
  Each is absent while unset; the counters ride along with each change and do not send an
  event by themselves. The event is also sent when a grace window opens or closes.
- `VoiceEngine::app_scene_changed` (provided, does nothing by default) and
  `VoiceService::app_scene_changed`.

### Changed

- The app's lifecycle opens a grace window for the live call's noise removal, so a moment the
  device is busy does not cost the call DeepFilterNet3: Tauri's resumed event and a window's
  focus change, and each `VoiceControl::app_scene`. A camera starting, the audio session
  activating and an audio route change open one through sew-call-client.

## 0.8.1 (2026-11-16, Sew 0.10.3)

### Changed

- Noise removal Off on iOS and Android means the full audio with no noise filtering: the OS's
  voice processing is off and the microphone is captured raw, with echo cancellation and gain
  control kept (sew-call-client's change). `set_noise_removal` during a call switches the live
  call's capture at once, both ways, with a short pause of the microphone while it reopens.
- The engine reads kessel-audio's events through sew-call-client's `AudioBridge::events`.
- DeepFilterNet3 (feature `dfn3`) is loaded when a call first needs it, not at start: at start
  the plugin only checks the weights file's pinned sha256 on its thread. The first call in
  Standard (or the first switch to Standard in a call) starts on RNNoise (on phones, the OS's
  processing alone) with `model_reason: loading` and steps up once the model is ready; the model is released after an
  idle time with no call and loaded again by the next call.

### Added

- The `noise_removal` state and event carry the phone fields `phone_mode` (`os`, `raw`),
  `phone_mode_reason` (`switch_failed`), `phone_mode_switches` and `phone_mode_gap_ms` on iOS
  and Android (absent elsewhere). `PhoneAudioMode` is re-exported.
- Android's unprocessed audio source: `Builder::android_unprocessed_supported(bool)`,
  `VoiceControl::set_android_unprocessed_supported(bool)` and
  `VoiceService::set_android_unprocessed_supported`, for the app's Android side to pass what
  `AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED` says (the plugin has no Android code
  of its own to read it). Without it, raw capture uses the voice recognition source. The engine
  seam gains the provided `VoiceEngine::set_android_unprocessed_supported` (a no-op by default).
- `Builder::dfn3_idle_unload(duration)` (feature `dfn3`): how long the model stays after the
  last call; the provided `VoiceEngine::set_dfn3_idle_unload` (a no-op by default). The noise
  removal state's `model_reason` can be `loading`.
- The fake engine: `FakeEngine::phone_noise` (a phone's capture switching with the setting, or
  failing to, with the pause `FAKE_SWITCH_GAP_MS`) and
  `FakeEngine::android_unprocessed_supported`.

## 0.8.0 (2026-11-16, Sew 0.10.2)

### Breaking

- 0.8.0 follows sew-call-client 0.8, which it re-exports (`sew_call_client`): sew-call-client's
  kessel-audio 0.2 changes show through it (see its CHANGELOG). This crate's own API only grows.

### Added

- Feature `dfn3` (sew-call-client's `dfn3`): Standard noise removal runs DeepFilterNet3's
  low-latency model (by Hendrik Schröter and the DeepFilterNet authors, MIT OR Apache-2.0),
  with RNNoise as its automatic step-down. The plugin loads the weights on a thread of its own
  at start from `Builder::dfn3_weights(path)`, by default `dfn3/dfn3_ll.nnef.tar` in the app's
  resource directory (the app bundles `dfn3_ll.nnef.tar`, `NOTICE`, `LICENSE-MIT` and
  `LICENSE-APACHE` there). Missing or altered weights leave Standard on RNNoise. The engine
  seam gains the provided `VoiceEngine::set_dfn3_weights` (refused by default).
- The `noise_removal` state and event carry sew-call-client's new `model`, `model_reason` and
  `step_downs` once DeepFilterNet3's weights were given (absent otherwise).
- Feature `noise-bench` (debug builds only; never in `default`): `VoiceControl::noise_bench`
  and `VoiceService::noise_bench`, the noise removal stage on the device's microphone for a
  while with no call, answered as JSON, for an app to wrap in a debug command of its own (no
  plugin command, no permission); the provided `VoiceEngine::noise_bench`.
- Noise removal for the microphone (desktop): `Builder::noise_removal(mode)` (the app's default,
  `standard` if never called), the commands `set_noise_removal {mode}` (`"off"`, `"standard"`;
  `"strong"` answers `noise_mode_unavailable`, an unknown name `invalid_args`) and
  `noise_removal`, both answering `{mode, active, reason?}` (`reason`: `budget`, `fault`,
  `unavailable`), and the event `noise_removal` with the same shape whenever it changes. A
  change mid-call takes effect from the next 10 ms block, without a click. The permission set
  `sew-voice:noise-removal` (not in `sew-voice:default`). `VoiceControl::set_noise_removal` and
  `noise_removal`, `VoiceService::set_noise_removal` and `noise_removal`, the engine seam's
  provided `VoiceEngine::set_noise_removal`, `noise_removal` and `noise_removal_events` (an
  engine without it takes `off` and refuses the rest), `NOISE_COMMANDS`, `wire::NOISE_EVENTS`,
  `PluginEvent::NoiseRemoval`, `SetNoiseRemovalArgs`, `UNAVAILABLE_NOISE_MODES`, and
  sew-call-client's `NoiseRemoval`, `NoiseRemovalState` and `NoiseRemovalReason`, re-exported.
  The fake engine runs it too. The plugin stores nothing: the host keeps the person's choice.

### Changed

- `off` (sew-call-client's): on Android, Off turns off the OS's noise suppression for a call
  that starts in Off (a change during a call takes effect from the next call). On iOS the OS's
  voice processing keeps its own noise suppression for now (a later kessel-audio release adds
  an unprocessed path). Echo cancellation and gain control stay on.

### Dependencies

- Through sew-call-client, updates the WebRTC dependencies (str0m fork updates). `sew-str0m` 0.25.3 and `sew-str0m-is` 0.12.2 now come from crates.io, with
  upstream str0m fixes for TWCC feedback runs (PR #1150), video-layers-allocation
  resolutions of 65536 (PR #1153), ICE candidates and STUN messages from port 0 or an
  unspecified address (PR #1148), and conflicting payload types in a remote SDP description
  (PR #1154), now rejected with an error; and a fork fix so that RTX this
  side declined for a codec stays declined after negotiation, while a later remote RTX that
  conflicts with a locked mapping is rejected. A host no longer needs a `[patch.crates-io]` row
  for `sew-str0m`; remove it if it has one.

## 0.7.0 (2026-11-15, Sew 0.10.0)

### Breaking

- 0.7.0 follows sew-proto 0.10 and sew-call-client 0.7, whose types it re-exports.
- sew-call-client 0.7 and sew-proto 0.10 (the re-exported engine and recording types are
  theirs; see their CHANGELOGs). The engine seam's `CallEvent` gains `RecordingControls`, and
  `CallHandle` gains the provided methods `server_controls` and `recording_controls` (an
  engine that implements the trait keeps compiling; without them it is an engine against a
  Sew that sends no recording controls).
- `RecordingControls` gains `record_unavailable` and `source` (it is `#[non_exhaustive]`).

### Added

- Record and Stop from Sew: when the call's Sew server computes each person's Record and Stop,
  the plugin takes them from the server instead of the host's rights. The
  `recording_controls` event, the `state` command's `recording_controls` and the `recording`
  event's `can_record` and `can_stop` keep their shapes; the controls gain `source: "sew"`
  (`ControlsSource`; written only as `sew`, absent means `host`: worked out from
  `set_recording_rights` as before) and Sew's `record_unavailable` hint (`recording_capacity`
  or `recorder_unavailable`, while `can_record` is `true`). Sew's values are still gated by
  the call state (both `false` unless connected or reconnecting), are both `false` until the
  server's first value, and are cleared by a move until the destination's arrive. The `state`
  command writes `recording_controls` whenever `source` is `sew`.
- The fake engine's server mode: `FakeEngine::set_server_controls` (new calls are to a Sew
  that computes them) and `FakeCall::set_server_controls` (a value, or `None`); a
  `FakeCall::move_to` clears the value as the real engine does.
- The contract fixture's `recording.controls.from_sew`.
- A DM call joins with the answer of Sew's `call/join` passed through unchanged: a host's
  `JoinProvider` returns `JoinAnswer::from_json` of the `CallJoinResponse` body (or an App
  server route's `join` holding it, `app_server_answer`), and `join(target, room)` with the
  DM's id as `room` connects as for a voice channel. `JoinAnswer::dm_call` and `DmCall` are
  re-exported from sew-call-client.

### Changed

- `set_recording_rights` is for Sew servers that don't send recording controls: it is still
  validated, answers `null` and is kept, but while the controls' `source` is `sew` the rights
  are not used. The plugin's own rule table is now Sew's (`sew_proto::recording::controls`),
  with the same answers.
- After a moderator move into a DM call, `room` (the `state` event, the re-join's
  `JoinRequest`) is the DM's id, not the call's id, as sew-call-client's `CallMoved::room`.

### Dependencies

- Through sew-call-client 0.7.0, updates the WebRTC dependencies (str0m fork
  updates). Includes upstream str0m fixes for TWCC feedback handling (PRs
  #1151 and #1152).

## 0.6.2 (2026-11-12, Sew 0.9.3)

### Added

- A decoded screen share's CPU guard reports its steps on the `errors` event as notices:
  `decoded_stepped_down` and `decoded_stepped_up` (`video_code::DECODED_STEPPED_DOWN`,
  `DECODED_STEPPED_UP`), `detail {sink_id, track, width, height}` (the new box). Also
  `video::DECODED_SCREEN_MAX_SIZE`, `video::DECODED_SCREEN_STEPS` and
  `video::decoded_screen_fit`.

### Changed

- The decoded fallback (a webview that can't decode the track's codec, such as WebKitGTK) no
  longer caps a screen share at 640x360: its box follows the sink's size from `video_sink` and
  `video_sink_update` (a viewer zoomed in asks for its box times the zoom) up to the received
  layer's size and at most 1920x1080, so a zoomed viewer gets the screen's real pixels. When
  its decoder falls behind real time (frames lost to a full queue, outputs over 300 ms late, or
  none at all, over a second), the box steps down through 1280x720 and 960x540 to 640x360 and
  the sink asks the media server for no larger a layer; it steps back up after five clean
  seconds (doubling after a failed step up, up to 40 seconds). A camera stays at 640x360.
- Through sew-call-client, a screen share's top layer is the screen at its own resolution
  (within the room's 1080p15 box) rather than a downscaled copy: a 1366x768 display publishes
  1366x768 beside its 540p layer.
- Through sew-call-client, the WebRTC stack moves to str0m 0.25 (`sew-str0m` 0.25.1, Alakazam
  Labs' fork, from its git repository until it is on crates.io). A host drops the four str0m
  rows from its `[patch.crates-io]`; this crate's Cargo.toml has none.

### Dependencies

- Through sew-call-client, updates the WebRTC dependencies (str0m fork updates).
- kessel-video 0.1.6 (from 0.1.5), here and through sew-call-client: on macOS and iOS an H.264
  session counts as hardware only when VideoToolbox confirms it (the software low-latency
  encoder no longer reports hardware); sew-call-client's hardware-name guard stays.

## 0.6.1 (2026-11-11, Sew 0.9.2)

Additions only. On sew-call-client 0.6.1 and sew-proto 0.9.2 (additive: group DM names,
system messages, DMs by latest activity).

### Added

- Which recording buttons to show: the command `set_recording_rights {room, my_perms, dm?,
  recording_enabled?, recording_dm_enabled?, record_capped?, agent?}` (`RecordingRights`,
  `VoiceControl::set_recording_rights`, `VoiceService::set_recording_rights`;
  `RECORDING_RIGHTS_COMMANDS`, permission `sew-voice:allow-set-recording-rights`, in the set
  `sew-voice:recording`) takes the host's word on the person's rights in the call's room. From
  it and the call (its state and room, who is in it, the recording and who started it) the
  plugin works out whether Sew would take a Record or a Stop now, as Sew checks them: the new
  event `sew-voice://recording_controls` `{can_record, can_stop}` (`RecordingControls`,
  `PluginEvent::RecordingControls`, `wire::RECORDING_EVENTS`) when either changes, the `state`
  command's `recording_controls` (absent while both are `false`), and the `recording` event's
  `can_record` and `can_stop` (`RecordingInfo`'s new fields; each written only when `true` and
  read as `false` when absent, so older payloads still parse). They are worked out again on
  every change of the rights, the state, the room, the participants (a required room's
  headcount) and the recording, and are `false` until the host sends the rights. The rights
  apply while the call is in their `room` and are forgotten when the call ends.
- The fake's `FakeCall::remove_remote`.

## 0.6.0 (2026-11-10, Sew 0.9.0)

Additions, and two breaks (below): `RecordingInfo` gains fields and is now non-exhaustive, and
the plugin is on sew-call-client 0.6 and sew-proto 0.9.

### Breaking

- The `recording` event (and the `state` command's `recording`) carries `trigger`
  (`"manual"`, `"auto"` or `"required"`, `wire::trigger`) and `required` (the room requires its
  recording: Sew refuses Stop `recording_required` while two or more people are in it). Both are
  always written; a payload without them reads as `"manual"` and `false`. `RecordingInfo` gains
  the two fields and is `#[non_exhaustive]`: code outside the crate that built one with a
  struct literal reads it from JSON instead.
- sew-call-client 0.6 and sew-proto 0.9: the types the plugin re-exports from them are theirs
  (see their CHANGELOGs).

### Added

- Record and Stop (Sew 0.9.0): the commands `start_recording` and `stop_recording` (no
  arguments; `null`), outside `sew-voice:default`, with their own permissions
  `sew-voice:allow-start-recording` and `sew-voice:allow-stop-recording` and the set
  `sew-voice:recording` (`RECORDING_COMMANDS`). Each is the person's own act, sent by the host's
  provider (sew-call-client's new `JoinProvider::recording`, `RecordingRequest` and
  `RecordingControl`, re-exported with `RECORDING_UNSUPPORTED`) with the person's session; the
  `recording` event follows Sew's answer. They reject `not_in_call`, `not_in_voice` (the join
  is held for a notice; `code::NOT_IN_VOICE`), `no_recording` (a Stop with none),
  `recording_unsupported` (`code::RECORDING_UNSUPPORTED`: the provider sends none), or Sew's
  refusal as the provider gave it (`recording_active`, `recording_required`, `cap_ceiling`,
  …). `VoiceControl::start_recording` and `stop_recording`, `VoiceService::start_recording`
  and `stop_recording`, and `CallHandle::start_recording` and `stop_recording` (provided:
  `recording_unsupported`). The fake records a Start's member alone and ends it on a Stop
  (`fake::FakeCall::controls`, `fail_next_control`). The contract fixture's
  `recording.controls` has the payloads.

## 0.5.1 (2026-11-10, Sew 0.8.3)

Additions only: nothing in 0.5.0's API changes or goes away.

### Fixed

- Updates the WebRTC dependencies to current upstream releases (dimpl 0.9, upstream str0m
  fixes). A host that repeats the `[patch.crates-io]` rows moves the
  str0m rows to `907e050bfa212a23394f4482110acef04cba8fc6` and drops the dimpl row: dimpl 0.9.0
  comes from crates.io.
- After a leave, a join is never refused `already_in_call` by the plugin's own engine. The
  leave reaches the engine through the call's `CallLeaver`, so a camera or screen command
  waiting on a device (a lid-closed MacBook camera, a camera switch whose new camera is slow to
  open) no longer holds it up; before, the leave waited for that command, and the next joins
  were refused until it ended (minutes, or a webview reload). The leave waits at most
  `real::LEAVE_WAIT` for the engine's answer and never for such a command (it is logged when
  it still holds the call past `real::TAKE_WAIT`).
- The real engine's end of a call stops only that call's camera and screen pipelines
  (`VideoBridge::close_call`): a late teardown never stops the next call's camera.
- The real engine offers to receive only the video codecs this device can decode: before each
  join it declares its video backend's OS decoders and the webview's `decode` (below) to the
  engine (`CallClient::set_video_decode`). VP8 is always offered; H.264 only when one of them
  decodes it, and never on Linux. Before, every desktop but Linux offered H.264 whatever the
  webview could decode. Without `decode`, nothing is assumed about the webview.
- The `video` event's `unsupported` is now set: this device can receive none of the track's
  codecs (it was always `false`). Before a track's first frame its `codec` is the first of the
  publisher's codecs this device receives.

### Added

- `join {…, decode?}`: the video codecs the webview decodes (`["vp8", "h264"]`, from its
  WebCodecs probe), for the engine's receive codecs; `JoinOptions::decode` and
  `JoinOptions::with_decode` for a native join; `VoiceEngine::join_decoding` (a provided
  method; the default ignores `decode` and joins).
- The video codec setting, a per-device user setting: the command `set_video_codec_preference
  {preference}` (`"automatic"`, the default; `"prefer_h264"`; `"prefer_vp8"`), with its own
  permission `sew-voice:allow-set-video-codec-preference`, in the `sew-voice:video` set
  (`VIDEO_CODEC_COMMANDS`). It answers the readback, which `video_caps` now also carries as
  `codec_preference` (left out by an engine without video publish): `{setting, effective,
  reason?}`, the codec a camera or screen turned on now publishes in (`"h264"` with a VP8
  backup, or `"vp8"`) and, only when Prefer H.264 can't apply, why (`"not_detected"`: no usable
  hardware H.264 encoder found at run time; `"platform"`: no run-time check on Linux, Android or
  Windows yet, or an iOS before 17.4; `"policy"`: the live call's media policy doesn't allow
  H.264). `"prefer_vp8"` also stops the device
  receiving H.264 from its next join. The engine keeps the setting until the process ends:
  persisting it is the host's job. `VoiceControl::set_video_codec_preference` and
  `video_codec_preference`, `VoiceService::set_video_codec_preference` and
  `video_codec_preference`, `VoiceEngine::set_video_codec_preference` and
  `video_codec_preference` (provided: `video_unsupported`, and no readback), the wire types
  `SetVideoCodecPreferenceArgs` and `CodecPreferenceInfo`, and sew-call-client's
  `VideoCodecPreference` and `CodecPreferenceReason`, re-exported.
- `VoiceEngine::release_calls` (a provided method; the default does nothing): leaves and
  releases a call the plugin lost hold of. `leave` with no live call calls it, and so does a
  join the engine refuses `already_in_call` (then joins once more), so a host recovers without
  a reload. `fake::FakeEngine::strand_call` and `releases` test it.
- `camera {on}` is refused with `no_frames` (`video_code::NO_FRAMES`) when the camera opened
  but gave no frame within 2.5 s; nothing is published until the first frame.
- A camera lost while sending (kessel-video's `DeviceLost`: a Continuity Camera gone) sends
  the `errors` event `camera_lost`, besides `local_video {camera: "off", reason:
  "camera_lost"}`; the track is unpublished and the lease released, and the call goes on.
- `local_video {camera: "paused", reason: "suspended"}` (`video_reason::SUSPENDED`): the
  camera says it is suspended (a MacBook's lid closed), `on` again when it comes back. It is
  no error.
- `camera {on}` without a device, with none chosen, prefers the camera that last gave frames
  (by its stable id) while it is listed and not suspended; else it opens without an id, which
  passes over a suspended default (kessel-video 0.1.5).

### Dependencies

- Needs sew-call-client with `CallLeaver`, `Call::local_id`, `VideoBridge::close_call`,
  `VideoError::NoFrames` and `CapturePause::Suspended`, `CallClient::set_video_decode`, the
  video codec preference (`VideoCodecPreference`, `effective_publish_codec`,
  `h264_encode_detection`) and `VideoTrackView::unsupported`, and kessel-video 0.1.5.

## 0.5.0 (2026-11-06, Sew 0.8.2)

### Breaking

- `StateSnapshot` has new public fields (`video`, `local_video`, `policy`, `has_video`; below),
  so a struct literal written for 0.4.1 no longer compiles. `StateSnapshot` is now
  `#[non_exhaustive]`: build one with the new `StateSnapshot::new(state)` and set its fields,
  so later fields are not breaking.
- `PluginEvent` has new variants (`Security`, `Roster`, `Quality`, `Incoming`, `Video`,
  `LocalVideo`, `VideoDevices`, `Policy`), so an exhaustive `match` written for 0.4.1 no longer
  compiles. `PluginEvent` is now `#[non_exhaustive]`: a `match` outside the crate needs a `_`
  arm, and later events are not breaking.
- Needs sew-call-client 0.5.0 (breaking there: `PublishRefused`'s discriminants) and
  sew-proto 0.8.2.
- kessel-audio comes from crates.io: drop its row from your `[patch.crates-io]` (the str0m and
  dimpl fork rows stay; the str0m row moves to `7faf99d17f34292b5c9f72e67f3d0332cd67c122`).

### Added

- Camera flip fix: switching the camera live (`set_video_device`, front to back on a phone)
  no longer leaves the publication paused with `camera_busy`. The engine closes the old camera
  before it opens the new one, since a phone runs one camera at a time. The new camera starts
  at a keyframe, and a new camera that fails to open brings the old one back.
- Self-view facing: the sink header's `flags` bit 3 (`video::flag::FRONT`, 8) marks a
  self-view frame from a front camera (mirror it) and bit 4 (`video::flag::BACK`, 16) one from
  a back camera; neither means unknown or external. The flag is set frame by frame, so a flip
  lands on the new camera's first frame. `VideoRecvItem::Facing { track, facing }` comes
  before a self-view's first frame and on each camera change.
- `VoiceControl::set_camera(false)` (CallKit's or Telecom's video button) says `local_video`
  `{camera: "off", reason: "system_ui"}`; the webview's own `camera {off}` still says
  `unpublished`, and the background's time limit `background`. `CallHandle::camera_off_because`
  (default: `camera` off) carries the reason. A source that ends on its own reaches
  `local_video` with its reason (`camera_lost`, `user_stopped`, `source_closed`, …).

Video. Additive for the webview and for hosts that implement `VoiceEngine` / `CallHandle`
(every new method has a default meaning "no video"); `PluginEvent` and `CallEvent` gain
variants, and `StateSnapshot` gains fields.

- Eleven commands, behind the new permission set `sew-voice:video` (not in
  `sew-voice:default`): `video_caps`, `video_devices`, `set_video_device`, `camera`,
  `screen_sources`, `screen` (on Windows the OS picker's parent is the calling window),
  `preview`, `video_sink`, `video_sink_update`, `video_sink_close`, `request_keyframe`
  (`VIDEO_COMMANDS`). Four events: `sew-voice://video`, `local_video`, `video_devices`, `policy`.
  The `state` command adds `video`, `local_video` and `policy` while they say something; voice
  payloads are unchanged. `video_caps` answers everything off (backend `null`) without video;
  permissions are `granted`, `denied`, `prompt` or `unsupported`; sink stats are cumulative.
- Frame sinks: one Tauri raw `Channel` per video element, a 32-byte little-endian header
  (`video::FrameHeader`) then the encoded frame; gated in Rust (nothing until a keyframe after
  an open, a reveal, a request or a broken track; a `reset` message on a broken track; nothing to
  a hidden sink; the union of a track's sinks handed to the engine as `TrackSettings`).
- The decoded fallback (`mode: "decoded"`): a sink whose webview can't decode the track's codec
  gets the engine's own decoder (`VoiceEngine::video_decoder`, for a codec `video_caps` lists in
  `decode_codecs`; the `FrameDecoder` seam with `DecoderSpec`, `DecodedFormat`, `DecodedFrame`,
  `DecodeFailure`, `DecoderWake`). Its outputs go out as I420 (kind 2), or RGBA (kind 3) when
  the webview has no WebCodecs (an empty `decode`), fitted to the sink and capped at 640x360 and
  15 fps; a self-view sink of such a webview is decoded too. A decoder error resets it, sends a
  `reset` message and asks for a keyframe. At most 4 decoded sinks (`MAX_DECODED_SINKS`); a fifth
  is refused with the new code `decoded_tiles_full` (`detail.max`). A decoded sink's stats are
  the decoder's. The fake engine decodes with `FakeEngine::enable_fake_decoder` (`FakeDecoders`)
  or any opener (`FakeEngine::set_video_decoder`); `decoded_unsupported` now means the engine
  can't decode the codec either.
- The engine side (module `video`): `CallHandle::video_frames` (the call's
  `VideoRecvItem` channel), `video_snapshot`, `set_video_settings`, `request_keyframe`,
  `video_sink_stats`, `camera`, `screen`; `VoiceEngine::video_caps`, `video_devices`,
  `set_video_device`, `video_device_events`, `screen_sources`, `preview`, `preview_keyframe`;
  `CallEvent::Video`, `LocalVideo`, `Policy`. The fake engine has video
  (`FakeEngine::enable_video`, `FakeCall::push_video` and friends, `RecordingFrameChannel`).
- The real engine (`real::CallClientEngine`) receives video with the new feature
  `video-core` (off by default; `video` adds kessel-video's system backends): `video_frames`
  maps the engine's `Call::video_frames()` item by item (track ids become track sids),
  `video_snapshot` and `CallEvent::Video` are the engine's remote cameras and screens (sent
  again on every `VideoAdded`, `VideoRemoved`, `VideoChanged`), `set_video_settings` keeps one
  engine sink per track for the union of the plugin's sinks (closed when disabled),
  `request_keyframe` goes to it, `video_sink_stats` are kept (not yet in the stats beacon).
  `video_caps` gains `receive` (`true` with `video-core`; `false`, as before, without).
  The camera and screen publish (`video-core`): `camera` and `screen` go through
  sew-call-client's `VideoBridge` over the engine's video backend (the lease, the policy, the
  encoders); the engine's `LocalVideo` and `MediaPolicy` become `local_video` and `policy`, and
  `video_caps` lists the backend's camera, screen and `publish_codecs`.
  The decoded fallback decodes with the engine's video backend (below: kessel-video's system
  backend with `video`, made on first use, or the host's through
  `CallClientEngine::with_video_backend`): `video_caps.decode_codecs` lists what it decodes.
  The adapter is `kessel::open_decoder` (and `kessel::decode_codecs`), with `video-core`.
- Video on phones. New feature `mobile` (sew-call-client's `mobile`). With `video-core` the
  real engine has a video backend: kessel-video's `system` with `video` (on iOS AVFoundation
  and VideoToolbox, on Android Camera2 and MediaCodec), built on first use, or the host's
  (`Builder::video_backend`, `CallClientEngine::with_video_backend`). On Android
  `Builder::android_video_context(AndroidContext)` passes the app's JNI handles
  (`CallClientEngine::with_android_video_context`). `video_devices` lists its cameras and
  permissions, `set_video_device` keeps the choice (the camera `camera {on}` opens when it names
  none). It is the engine's one backend: the camera and screen publish, the native sinks and the
  decoded fallback all use it. kessel-video is 0.1.1 from crates.io (the iOS and Android
  backends, `apple_pixel_buffer`); its `[patch.crates-io]` row is gone.
- Camera permission: commands `camera_permission` and `request_camera_permission` (in
  `sew-voice:video`, now thirteen commands), `VoiceControl::camera_permission` and
  `request_camera_permission`, `VoiceEngine::camera_permission` and
  `request_camera_permission` (default `unsupported`).
- The app's scene: `VoiceControl::app_scene(AppScene::Background | Foreground)`, separate from
  `suspend`/`resume` (audio interruptions only). Background while the app or the video backend
  (`VoiceEngine::video_background_events`, kessel-video's `BackendEvent::Background`) says so,
  foreground when both do. In the background every webview sink is hidden (its track disabled
  at the media server) and only native sinks stay on; back in front the visible sinks restart
  at a keyframe, asked of each track. `VoiceEngine::app_scene` (the real engine tells the
  Android backend) and `CallHandle::app_scene` (the combined signal: the hook for pausing the
  camera publish, later). `VoiceControl::device_orientation(degrees)` for Android
  (`VoiceEngine::device_orientation`).
- Speaker with video: `VoiceListener::video_changed(has_video)` when the call gains or loses
  video (this device's camera or screen on or paused, or an unmuted remote one), right after the
  `video` or `local_video` event; `VoiceControl::has_video()` and the `state` command's
  `has_video` (present only while true). The plugin still never sets the audio route.
- Native sinks (module `native`, `video-core`): `VoiceControl::open_native_sink(target,
  max_size, consumer)` with `NativeSinkTarget::Track(sid)` or `ActiveSpeaker` (follows the
  speaker, at least 1.5 s each, with a keyframe request and a `Switched` event on every
  switch), the media server's layer for `max_size` at 30 fps, and the one sink that stays on in
  the background. H.264 tracks come as access units (`NativePayload::H264`;
  `h264_annex_b_to_avcc`, `h264_parameter_sets` for `CMSampleBuffer`s), VP8 tracks decoded by
  the video backend (`NativePayload::Decoded`, a `CVPixelBuffer` on Apple). `NativeSink`:
  `track`, `set_max_size`, `request_keyframe`, `close` (and on drop), `stats`.
  `VoiceEngine::native_video_backend`. On macOS and iOS (with `video`)
  `NativePayload::apple_pixel_buffer()` answers a decoded frame's `CVPixelBufferRef`, borrowed
  while the frame lives (`CVBufferRetain` it to keep it).
- Capture (`video-core`, over the engine's one video backend): `video_devices` events on
  camera hot-plug and on every `set_video_device`, `screen_sources` (thumbnails as base64 PNGs
  at most 320 px wide), and `preview`: the camera outside a call with one 360p VP8 encoder, its
  frames to `local:camera` sinks with the self-view flag, `preview_keyframe`, and the camera
  closed at once on `{on: false}`. `CallClientEngine::video_capture()` is the engine's
  `VideoCapture`, the one the camera publish opens through: one opener holds the camera, so
  `camera {on}` takes it over from a running preview (the preview's channel ends; the
  self-view goes on from the call's own keyframe), and `preview {on}` while the camera is
  published opens no second one (the call's self-view feeds `local:camera`).
- `set_video_device` during a call switches the published camera at once (the same encoders,
  from a keyframe); without a call it is kept for the next `camera {on}` and `preview`.
- Screen publish: `screen {on, source?}` opens the listed source or the OS picker (over the
  calling window on Windows) at most 1080p15 (lower when `policy.screen` says so), with the
  screen content hint, and publishes it under `self_stream`. A hidden window is
  `local_video {screen: "paused", reason: "hidden"}` (frames stop, the track stays); back,
  every layer starts on a keyframe; stopped from the OS (`user_stopped`), its window closed
  (`source_closed`) or the permission revoked (`screen_denied`) unpublishes it, releases the
  lease and sends `local_video {screen: "off", reason}`. A camera another app took is `paused`
  with `camera_busy`; one that went away is `off` with `camera_lost`.
- `video_caps` gains `self_view` (the `local:camera` / `local:screen` sinks are fed in a call
  as well as by the preview) and `live_switch` (`set_video_device` switches a published
  camera), both `true` in the real engine with a video backend; missing in an older payload,
  both read as `false`.
- In-call self-view: while the camera or a screen is published, its `h` (camera) or `q`
  (screen) layer's plaintext output goes to the `local:camera` / `local:screen` sinks with the
  self-view flag (no second encoder, nothing sent); their keyframe requests go to that layer.
- New codes `screen_not_found` and `capture_failed` (`detail.error`), and `wire::video_reason`
  for `local_video.reason` (`hidden`, `background`, `thermal`, `user_stopped`, `source_closed`,
  `video_disabled`).
- iPhone screen share. New feature `ios-screen-ring` (turned on by `mobile`; iOS only, with
  `video-core`), on kessel-frame-ring 0.1.1 from crates.io. `VoiceControl::screen_share_ring(
  app_group_container)` arms a ring at `<container>/sew-screen.ring` for the call; the app's
  broadcast upload extension writes the screen's NV12 frames into it, and the plugin reads the
  newest about every 10 ms and publishes it as the call's screen (the same publish path as a
  desktop screen, at most 720p). The share ends when the extension finishes or dies, stays
  quiet 2 s without running, or the ring is lost; a quiet running extension keeps its share
  (the last frame again each second). Every frame is checked before use (the extension is
  another process). New listener method `VoiceListener::screen_share_changed(active)`, after
  the `local_video` event that turned the screen on or off (any platform). New
  `CallHandle::screen_share_ring` (default `screen_unsupported`). Module `screen_ring`
  (`RingPump`, `drive`, `ScreenShareSink`) for hosts with their own publish path.
  docs/native-voice-sdk.md §3b gives the extension's contract and Android's MediaProjection
  steps (the app's consent, its `mediaProjection` foreground service, then `screen {on}`).
- Native sinks keep up: the sink's thread runs at the user-interactive QoS class on Apple
  (`pthread_set_qos_class_self_np`; the VP8 decoder's thread starts from it); VP8 frames the
  decoder has no room for (`Busy`) wait in order in a backlog of 8 (`native::DECODE_BACKLOG`)
  and go in as outputs make room, a keyframe supersedes the deltas waiting before it, and an
  overflow drops them with a keyframe asked and the deltas after it skipped (they were dropped
  silently before); a discontinuity resets the decoder instead of reopening it.
  `NativeSink::stats()` answers `NativeSinkStats` (frames in and out, fps, decode time from
  submit to output and its two parts, to the decoder's wake and from the wake to the sink's
  thread, inputs in the decoder, conversion and consumer times, the queue, drops by reason,
  keyframes asked, frames handed over as CPU planes, the step-down), logged every 10 s while
  the sink is open. When OS-buffer conversion fails the sink logs it once and hands over NV12
  planes. The step-down: more than 3 drops within 2 s ask the media server for the 180p layer
  (`native::LOW_LAYER`); 10 s with no drop and a decode under a third of the frame interval go
  back up (the wait doubles after a quick relapse, up to 80 s).
- Camera publish on phones:
  - **No prompt.** The plugin never asks for the camera on its own: `camera {on}`,
    `preview {on}`, `VoiceControl::set_camera` and a join's camera need the permission granted,
    else they reject with the new codes `camera_permission_not_determined` or
    `camera_permission_denied`, opening nothing (`video_code`). `request_camera_permission`
    stays the one call that prompts, on the app's camera button.
  - **Background.** The real engine's `CallHandle::app_scene` pauses the camera publish in the
    background: capture and encoding stop and the track is muted at the media server, keeping
    the publication and the lease; `local_video` says `{camera: "paused", reason:
    "background"}` (`video_changed` stays true). Back in front it unmutes and every encoder
    starts at a keyframe; after 5 minutes in the background the camera turns off with
    `{camera: "off", reason: "background"}`. A camera turned on in the background pauses at
    once.
  - **CallKit and Telecom.** `VoiceControl::join_with(args, JoinOptions)` (`JoinOptions::
    with_camera()`, `.camera_device(id)`): the camera turns on as soon as the call is connected
    and the app is in front (never from the lock screen); its refusals come back as
    `local_video {camera: "off", reason: <code>}` and the call goes on.
    `VoiceControl::set_camera(on, device)` for the system UI's video button.
  - **Never self in the picture in picture.** An active-speaker native sink skips this device's
    tracks and our own member's; `Track("local:camera" | "local:screen")` or an `is_self` track
    is refused with `unknown_track` (`detail.self_view: true`).
  - Docs: orientation (Android `device_orientation`; iOS turns frames itself, iOS 17+), the
    camera never touching the call's audio session.
- kessel-video 0.1.3 (its Apple frameworks link on their own, also from a static library; the
  README lists them for apps built with `-ignore_auto_link`).

## 0.4.1 (2026-11-06, Sew 0.8.1)

Additive. Needs sew-call-client 0.4.1 and sew-proto 0.8.1.

- `Builder::crypto_provider(Arc<CryptoProvider>)`: the rustls crypto provider of the engine's
  TLS. Without it, the process default (`CryptoProvider::install_default`), else ring through
  the new default feature `builtin-ring-provider` (sew-call-client's); with that feature off
  and neither, a join fails with `engine_stopped`, its detail naming `no_crypto_provider`.
- The phone audio backend. On iOS and Android (`sew-call-client/mobile`, with `audio`) a
  call's audio is kessel-audio's OS voice processing (VoiceProcessingIO; AAudio's
  voice-communication preset) with the OS's echo cancellation and noise suppression on;
  desktop keeps cpal. `real::system_audio()` is sew-call-client's `platform_audio_config`.
  (kessel-audio comes from crates.io since 0.5.0; no `[patch]` row is needed.)
- `VoiceControl`'s `session_activated`, `session_deactivated`, `suspend`, `resume` and
  `route_changed` now reach kessel-audio (they did nothing before): the real engine keeps one
  `AudioSession` for the app, so an event before the call applies when its audio starts, and
  on iOS the microphone and speaker open only after `session_activated`. The plugin still never
  configures `AVAudioSession` or the Android audio mode.
- Device keys on sign-out. `VoiceControl::forget_server(install_id)` deletes the devices of one
  Sew install (a hardware key through the host's `HardwareDeviceKey::delete`) and its pins,
  answering the removed `DeviceKeyId`s; refused with `in_call` during a call, `device_store`
  when the store fails. `VoiceControl::known_device_keys()` lists every key the store holds.
  The same as `VoiceService` methods, `VoiceEngine::forget_server` / `known_device_keys`
  (defaults: no devices), and two webview commands, `forget_server {install_id}` and
  `known_device_keys`, answering `[{install_id, member_id, device_scope, account}]`
  (`DeviceKeyInfo`, `ForgetServerArgs`). They are not in `sew-voice:default`: allow them with
  `sew-voice:device-keys` or `sew-voice:allow-forget-server` / `allow-known-device-keys`.
  `DEVICE_KEY_COMMANDS` lists them; `COMMANDS` stays the eight. New error codes `in_call` and
  `device_store`. The fake engine has `set_device_keys`, `fail_next_forget` and `forgets`.
- Call details, for a call UI that shows more than the frozen events: the call's key state
  and security code (`sew-voice://security`, `SecurityInfo`, from sew-call-client's
  `CallSecurity`), every media participant with its engine identity and label (`member`,
  `recorder` or `not_in_session`; `sew-voice://roster`, `RosterEntry`), the connection quality
  of each stats window (`excellent`, `good`, `poor`, `lost`, `unknown` with the window's loss,
  concealment, jitter and round trip; `lost` while reconnecting; `sew-voice://quality`,
  `QualityInfo`), and an incoming DM call (`sew-voice://incoming`, `IncomingCall`). Three
  commands: `call_details` (all four, for a window opened mid-call; `CallDetails`), `ring
  {call_id, target, room, started_by?, silent?, reason?}` and `ring_ended {call_id}`; a `join`
  with the ring's `target` and `room` accepts it and clears it. They are not in
  `sew-voice:default`: allow them with the new set `sew-voice:call-details` (or
  `allow-call-details`, `allow-ring`, `allow-ring-ended`). `DETAIL_COMMANDS` and
  `DETAIL_EVENTS` list them; `COMMANDS` and `EVENT_NAMES` are unchanged, and so are the frozen
  events' payloads.
- `VoiceListener::on_incoming` (a ring, then `None`); `VoiceControl::ring`, `ring_ended`,
  `incoming` and `details`; `VoiceService::details`, `ring`, `ring_ended`, `incoming`.
- An engine reports them through `CallHandle::security`, `roster` and `quality` (defaults:
  none, none, `unknown`) and `CallEvent::Security`, `Roster` and `Quality`; the fake call has
  `set_security`, `set_roster` and `set_quality`. `tests/native-voice-details.json` has the
  exact payloads.

## 0.4.0 (2026-11-05, Sew 0.8.0)

- Needs sew-call-client 0.4 and sew-proto 0.8. The plugin re-exports sew-proto's
  `ConsentAsk` and `ConsentChoice`, so the new sew-proto is a breaking change here. The
  plugin's own API is unchanged.

## 0.3.0 (2026-11-05, Sew 0.7.4)

- Needs sew-call-client 0.3.0 (breaking there: `VaultConfig.platform`, and the vault's
  `ensure_device` / `enroll` return `device::DeviceKey`). The plugin's own API change is additive.

- The native side for phones (additive):
  - `VoiceListener` (`on_state`, `on_participants`, `on_self_mute`, `on_recording`,
    `on_error`, `on_devices`; empty defaults) and `Builder::listener`: called after each
    `sew-voice://` event, in order, under the plugin's lock, with the same payload.
  - `SelfMute` (`muted`, `deafened`, `self_muted`, `server_muted`, `speak_denied`).
  - `VoiceControl`, managed as Tauri state: `join`, `leave` (safe to repeat), `set_muted` and
    `set_deafened` (`not_in_call` without a call, as the webview's `mute`), `consent`,
    `withdraw_consent`, `snapshot`, `network_changed`, and `session_activated`, `session_deactivated`, `suspend`, `resume`
    and `route_changed` (to kessel-audio unchanged).
  - `CallHandle::network_changed` and `VoiceEngine::audio_session` (`AudioSessionEvent`),
    with defaults that do nothing; `VoiceService::with_listener`, `VoiceService::network_changed`
    and `VoiceService::audio_session`; `fake::RecordingListener`.
  - The real engine's call (`CallClientEngine`) forwards `network_changed` to sew-call-client's
    `Call::network_changed`. Its `audio_session` still does nothing: kessel-audio's phone
    session hooks are not in the pinned kessel-audio yet.
  - `ConsentAsk` and `ConsentChoice` re-exported from sew-proto (`ConsentPrompt::title_en`,
    `text_en`, `choices_en`: the Sew App kit's consent words).
- A held join's `state` event (`consent_required`) now comes before its `recording` event with
  the notice (it came after), for a fresh join and a re-join alike.
- iOS and Android: no device enumeration between calls (`CallClientEngine::with_mls` sets no
  lister there; `real::system_devices` is desktop-only), and `keyring-store` refuses to build.
- `tests/sew-native-voice-listener.json`: the listener's exact calls per scenario, checked by
  `tests/listener.rs`.
- `Builder::hardware_device_key(key)`: the device key in the Secure Enclave or StrongBox/TEE
  through `HardwareDeviceKey` (re-exported, with `DevicePlatform`). No software fallback: a key
  error fails the join with `e2ee_refused`; it replaces `Builder::device_key_store`.
- `Builder::device_platform(platform)`: the platform the device enrols as. Default from
  `target_os` (`ios`, `android`, otherwise `desktop`; it was always `desktop`).
- Feature `sim-software-key` (off; iOS simulator and x86 Android emulator builds only):
  `SimSoftwareKey`, a software stand-in for the hardware key.
- Fix (through sew-call-client): a call Sew ends with `media_path_down` (or another reason the
  key protocol cannot name) ends with that reason, not `disconnected`.
- `ended.reason` `credential_expired` (`wire::reason::CREDENTIAL_EXPIRED`, in the contract
  fixture's fallbacks): the call credential expired (Sew refused a renewal `expired`, or no
  renewal got through before it ran out). A renewal Sew refuses `signed_out` ends
  `signin_required`, also when Sew's call socket closed first.

## 0.2.0 (2026-11-04, Sew 0.7.3)

- Needs sew-call-client 0.2.0. Breaking: `JoinRequest` has `recording_notice` (below).

- Recording consent: nobody is recorded without saying yes, and no answer is never a yes.
  - Commands `consent {granted, notice_version}` and `withdraw_consent` ("Stop recording me"),
    with their permissions (`allow-consent`, `allow-withdraw-consent`, both in
    `sew-voice:default`).
  - The `sew-voice://recording` event (`RecordingInfo`: the recording, `my_consent`, the notice
    as Sew's `consent_prompt` while pending, the participants' answers, `recorder_present`),
    `null` once none is active; the `state` command's `recording`.
  - A join into a recorded room is held: `join` answers with an empty `call_id` and the state
    is `consent_required {recording_id, notice_version}` (no microphone is opened) until
    `consent` or `leave`; `call_id` follows once Sew lets the join in.
  - The recording leave reasons `recording_declined`, `recording_withdrawn` and
    `recording_consent_timeout` (`wire::reason::RECORDING`), and the command errors
    `no_recording`, `recording_consent_required` (the notice changed; `detail` has the new
    one) and `consent_unsupported`.
  - In Rust: `CallState::ConsentRequired`, `PluginEvent::Recording`, `StateSnapshot::recording`,
    the engine's `CallEvent::Recording` and `CallSnapshot::recording`, and
    `CallHandle::consent` / `withdraw_consent` (defaults answer `consent_unsupported`, so other
    engines keep compiling). `fake::FakeProvider::refuse_next`, `fake::FakeCall::set_recording`,
    `consents`, `fail_next_consent` and `fake::consent_required` drive it without Sew.
  - `JoinRequest` has `recording_notice` (sew-call-client's; the provider forwards it).
  - The contract fixture (`tests/native-voice-contract.json`) has the `recording` payloads, the
    held `state_snapshot` and `ended.recording_reasons`.

## 0.1.0 (2026-11-03)

- First published version.
- A Tauri 2 plugin with six commands (`join`, `leave`, `mute`, `devices`, `set_device`, `state`),
  five events (`sew-voice://state`, `participants`, `speaking`, `devices`, `errors`) and their
  permission files.
- The real engine over `sew-call-client` (`real::CallClientEngine`) and an in-memory fake engine
  (`fake`).
- The host's `JoinProvider` keeps the sign-in in Rust; `Builder::device_key_store` takes the
  host's own device key store.
- The JSON contract is pinned in `tests/native-voice-contract.json`.
- `EngineError` and the engine's `CallEvent` are `#[non_exhaustive]`.
- Licence: MIT OR Apache-2.0.
- The `state` event and the `state` command carry the call's `target` and `room` (from
  `connecting` until `ended`; absent while `idle`). A moderator move sends a `state` event with
  the destination `room`. Additive on the wire: both fields are written only when present.
  In Rust, `PluginEvent::State` holds a `StateEvent` (the `CallState` plus `target` and
  `room`), `StateSnapshot` has `target` and `room`, the engine's `CallEvent` has `Moved {room}`
  and `CallHandle` has `moved_room()` (default `None`).
- `set_device` takes `"default"` (`DEFAULT_DEVICE`) for the OS default, followed when it
  changes. `VoiceEngine::set_device` takes `Option<DeviceChoice>` (`Default` or `Id`).
- The default engine lists the audio devices on first use (the first `devices`, `set_device`,
  `join` or `device_events`), not at app launch, and polls every 2 s only between calls while
  something is subscribed. `VoiceService::start` no longer subscribes at once.
- `StoredDevice` is re-exported, so a host's `DeviceKeyStore` needs no sew-e2ee dependency.
