# ADR-0044 — Third-party cameras over RTSP 1.0 and MJPEG on the trusted LAN

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc, decided on 2026-12-20; its rules are unchanged, and
  two consequences were aligned on acceptance with ADR-0047 (O-93, R-NF-24)
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-HW-15, R-HW-26 to R-HW-29, R-SEC-1, R-SEC-3, R-SEC-4, R-SEC-5, R-CTL-2, R-UI-2,
  R-UI-30, R-NF-24, R-SAFE-11, A5 · O-93 · ADR-0011 · ADR-0014 · ADR-0025 · ADR-0026 ·
  ADR-0047 · ADR-0048 ·
  [design system 15](../design/system/15-control-panel-and-throttle.md) §6, §7 ·
  [04](../plan/04-architecture.md) §2, §9.3 · [05](../plan/05-roadmap.md) M5 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/ip-camera-protocols/docs/research/ip-camera-protocols.md)

## Context

@greluc added camera support at priority S on 2026-12-20: third-party cameras on the layout and on
trains, over LAN and WLAN, with a live view in a panel, the train camera with its throttle,
snapshots and recordings. Cameras that speak Spurwerk Link and image analysis of camera pictures
are out of scope.

The research on branch `research/ip-camera-protocols` (never merged, every source read on
2026-12-20, nothing installed or run) found:

- Cameras speak RTSP 1.0 (RFC 2326) with RTP, carrying H.264, H.265 or MJPEG, or serve MJPEG and
  JPEG over HTTP. No camera with RTSP 2.0 was found; WHEP is an Internet-Draft, and the only
  camera offering it does so over plain HTTP.
- RTSP 1.0 defines no TLS; RTSPS and SRTP are vendor additions, off by default. Credentials go as
  Basic or as Digest, which ONVIF Core 26.06 defaults to MD5. Cameras with TLS carry self-signed or
  IEEE 802.1AR device certificates that an operating system's trust store does not hold.
- `retina` 0.4.22 (MIT OR Apache-2.0, pure Rust) handles RTSP 1.0 with Basic and Digest for
  H.264, H.265 and MJPEG, without TLS or SRTP.
- Axis cameras announce themselves over mDNS (`_axis-video._tcp`); ONVIF discovery is
  WS-Discovery on UDP 3702, another multicast group; many cameras announce nothing.
- No commercial train camera publishes its protocol; a DIY module on an ESP32 serves MJPEG over
  HTTP.

A5, R-HW-15, R-SEC-4 and the data-flow inventory covered command stations and JMRI, not cameras,
which unlike them carry credentials. The emergency stop runs on a path of its own (ADR-0011).

## Decision

1. **Protocols.** Spurwerk supports RTSP 1.0 with RTP interleaved over TCP, unicast only, for
   H.264, H.265 and MJPEG, and MJPEG or JPEG over HTTP and HTTPS. RTSP 2.0, WHEP, RTP over UDP,
   RTP multicast, ONVIF and WS-Discovery are not supported before 1.0. H.265 is shown only by
   builds with the Cargo feature `hevc`, which no release contains (ADR-0047 rule 7, O-93); a
   release recognises an H.265 camera and tells the user in text to switch it to H.264 or MJPEG.
2. **Finding a camera.** The user enters a camera by hand (address, port, path, credentials), or
   confirms one that mDNS discovery found while the connection dialog is open (R-HW-15, D5), from
   the camera service types this ADR lists, starting with `_axis-video._tcp`. Nothing is
   contacted before the user confirms it.
3. **Cameras without TLS.** A5 and R-HW-15 extend to cameras: a camera without TLS, which every
   RTSP camera is, is reached only on the trusted LAN segment, on LAN or WLAN. When the user adds
   one, the dialog says once that its password crosses the network readable with Basic and weakly
   protected with Digest-MD5. Basic over a plain transport is used only after the user allows it
   for that camera; Digest is preferred whenever the camera offers it.
4. **Cameras with TLS.** An HTTPS camera is verified with the operating system's trust store
   (R-SEC-4). When that fails, the dialog shows the certificate's SHA-256 fingerprint, and the
   user may pin it; a pinned certificate that changes stops the stream until the user pins the
   new one.
5. **Where things are kept.** A camera, its address and its pinned certificate are a hardware
   connection in the settings; its user name and password live in `store-secrets`, never in a
   backup or a log. A Project holds only a reference to a camera at a place on the plan and
   shows "camera not configured" where the reference does not resolve (R-SEC-3). The Collection
   ties a train camera to a vehicle; the throttle of that vehicle, or of a train it runs in, shows
   its picture (R-CTL-2). When a camera counts as stalled or lost, and how often it is tried
   again, are settings of the camera, with the defaults of the design system (15 §7).
6. **Apart from the emergency stop.** Video runs on threads, queues and buffers of its own and
   shares no lane, thread, lock or queue with the stop latch or the operation runtime (ADR-0011).
   A stalled or lost camera never affects driving. A camera picture is never feedback, occupancy
   or a safety input, and automation cannot read it. The fault-injection
   suite (R-SAFE-11) includes a camera that floods the app with data and one that hangs.
7. **Data flows.** A camera is the destination D8 of the data-flow inventory: stream and snapshot
   requests and the camera's credentials, only while its view, a throttle showing it or a
   recording of it is open. D5 adds the camera service types to its queries.
8. **Desktop app; relay after 1.0.** Cameras are a feature of the desktop app in M5;
   `spurwerk-headless` connects to none. After 1.0 the server variant may connect to cameras and
   relay their video to its paired clients (R-HW-29, D4): the camera's stream copied without
   decoding or re-encoding, over the TLS of `server`, on threads apart from the operation runtime
   and the stop listeners, with a limit of clients per camera; the camera's credentials never
   leave the server.

The decoder and recording writer, with their native code and patent position, are decided in
ADR-0047; the storage, limits and metadata of snapshots and recordings in ADR-0048.

## Consequences

- Network cameras that send H.264 or MJPEG and the ESP32 train camera work in every release, with
  no new multicast group and no new discovery protocol. A camera set to H.265 has to be switched to
  one of them, or needs a build with `hevc` (rule 1).
- Camera credentials cross the trusted LAN segment unencrypted or as MD5 Digest; the user is told
  so, and the risk sits where A5 already places that of the Z21 and JMRI.
- No RTSPS: a camera that offers only RTSPS is not supported until an RTSP client with TLS is
  chosen in a new ADR.
- Commercial camera locomotives with unpublished protocols are not train cameras in Spurwerk.
- Without ONVIF, Spurwerk makes no claim about ONVIF compatibility and needs no stance on the
  ONVIF brand rules.
- Video adds load to the desktop app; its performance target is R-NF-24 (ADR-0047 rule 8).

## Alternatives considered

- **Refuse cameras without TLS** — rejected: almost no RTSP camera offers TLS, so camera support
  would shrink to a few HTTPS MJPEG cameras.
- **Digest only** — rejected: cheap and DIY cameras offer only Basic; the user decides per camera.
- **WS-Discovery for ONVIF cameras** — rejected before 1.0: a new multicast destination, a SOAP
  parser of untrusted input and the open question of what a non-member may call ONVIF support,
  for cameras the user can also enter by hand.
- **RTP multicast** — rejected: it adds a multicast destination and firewall trouble for little
  gain on a desktop app.
- **WHEP** — rejected: still a draft, WebRTC's native code, and the only camera offering it does
  so over plain HTTP.
- **Always pin certificates** — rejected: a camera with a certificate from a trusted authority
  then needs a needless confirmation.
- **Cameras only in the settings, no reference in the Project or the Collection** — rejected: the
  user would pick the camera anew for every place and every train.
- **Re-encode on the server for the relay** — rejected: it needs an encoder, with its native code
  and patent fees, on the server.
