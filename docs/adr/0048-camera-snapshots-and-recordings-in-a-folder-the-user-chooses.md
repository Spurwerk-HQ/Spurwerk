# ADR-0048 — Camera snapshots and recordings in a folder the user chooses

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-21.

- **Status:** Proposed. Decided by @greluc on 2026-12-21
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** R-HW-28, R-SEC-3, R-NF-14, R-NF-15, R-NF-17, R-COL-1, R-TRK-12, A3 · ADR-0005 ·
  ADR-0015 · ADR-0023 · ADR-0029 · ADR-0041 · ADR-0044 · ADR-0047 ·
  [design system 15](../design/system/15-control-panel-and-throttle.md) §7 ·
  [04](../plan/04-architecture.md) §3.5, §6.1, §8.1

## Context

ADR-0044 lets the desktop app take snapshots and recordings of a camera (R-HW-28) and leaves their
storage, limits and metadata to an ADR of their own. ADR-0047 records a recording as the camera's
stream copied unchanged into fragmented MP4 and decodes H.264, H.265 and MJPEG into frames.

- The data root holds what the app keeps for the user; Project files and exports are files the
  user saves where they choose (R-NF-14). The data root goes into backups and is deleted on
  uninstall (R-NF-15, R-NF-17).
- The Collection keeps up to 20 photos per item (A3) under the rules of ADR-0041; images attached
  to a Project follow ADR-0005 rule 3. Neither accepts video.
- A camera that sends H.264 or H.265 yields no picture file of its own, only decoded frames. A
  camera's JPEG can carry the camera's metadata, such as its serial number.
- Exported files carry no user names, host names, absolute local paths or other hidden metadata
  (R-SEC-3).
- In the Flatpak the app writes outside its own folder only where the file-chooser portal granted
  it (`platform-native`, 04 §3.5); the portable version writes nothing outside its folder on its own
  (R-NF-13).
- A camera can show people near the layout. Image analysis of camera pictures is out of scope
  (ADR-0044).
- "Snapshot" already names the model thread's state (04 §5.1), autosave and CV snapshots;
  "recording" names session recordings (R-SIM-9).

## Decision

1. **Terms.** A *camera snapshot* is one picture of a camera saved as a file; a *camera recording*
   is a camera's video saved as a file. Neither is a session recording or a model snapshot.
2. **A folder the user chooses.** Camera snapshots and camera recordings go into a folder the user
   chooses, one for snapshots and one for recordings, kept in the settings and changeable there.
   The first snapshot and the first recording open the system's folder dialog (in the Flatpak the
   file-chooser portal), with the subfolder `Spurwerk` of the user's pictures folder or videos
   folder preselected; nothing is written before the user confirms. The same applies in every
   package; the Flatpak gets no filesystem permission for this.
3. **Not app data.** The folders are outside the data root (R-NF-14): their files are not in a
   backup (R-NF-17), and uninstalling leaves them, as it leaves Project files and exports
   (R-NF-15).
4. **Snapshot format.** A camera snapshot is the decoded picture as shown, written as PNG, whatever
   the camera's codec. It carries no metadata except the picture's colour information; a camera's
   own JPEG and its metadata are never written.
5. **Recording format.** A camera recording is the fragmented MP4 of ADR-0047. It carries only what
   the format requires, with the creation time in UTC: no camera address, user name, host name,
   path or text of its own (R-SEC-3).
6. **File names.** A file is named after the camera's name, which the user gave it, and the local
   time it was started, such as `Station east 2026-12-21 14-03-07.png`; characters a file system
   does not allow are replaced. An existing file is never overwritten.
7. **Into the Collection or a Project.** From a camera view, a camera snapshot can be added as a
   photo of a Collection item or attached to the open Project. Both go through the ordinary import,
   so ADR-0041 or ADR-0005 rule 3 applies to them. A camera recording can be neither.
8. **Limits.** A camera recording ends when it reaches its length, a setting with a default of
   60 minutes, or when less than 2 GiB would stay free on its target; a camera snapshot is refused
   below the same floor. Each says so in a message. There is no limit on the number of files, and
   the app deletes none of them. A write error also ends a recording; what was written stays
   playable (ADR-0047 rule 2). A3 and the size limits of the Collection do not change.
9. **People in the picture.** At the first camera snapshot or camera recording the app says once
   that camera pictures may show people and stay on this computer. A running recording is always
   shown (design system 15 §7). The app sends camera snapshots and camera recordings nowhere: not
   to Depot (D7, ADR-0029), not to clients of `server` (D4), and it has no way to upload them. It
   neither recognises nor blurs faces.

## Consequences

- The user's own folders hold the files, and Spurwerk's data root and backups do not grow with
  them; the user keeps or deletes them like any other picture or video.
- A snapshot of an MJPEG camera is larger as PNG than the camera's JPEG, and it holds exactly what
  the user saw, without the camera's metadata.
- The format register's PNG row gains camera snapshots; the MP4 row is ADR-0047's.
- The settings gain the two folders, the length of a recording and whether the notice about
  people was shown.
- No extension capability covers cameras, camera snapshots or camera recordings (08); giving
  extensions one needs a decision of its own.
- ADR-0044 waits only for ADR-0047 from here on.

## Alternatives considered

- **A camera folder in the data root** — it would grow with every recording, enter every backup
  and be deleted with the app, while the files are the user's own.
- **Snapshots straight into the Collection or the Project** — a recording would then have no
  place, and a picture of the layout is not always a photo of an item.
- **The camera's JPEG as it arrived** — two snapshot formats and the camera's metadata to remove,
  for a smaller file.
- **Camera name, codec and size as text in the files** — more metadata that travels with the
  file; the name of the file already says which camera and when.
- **Only the free space as a limit** — a forgotten recording would run until the disk is nearly
  full.
- **A quota per camera that deletes the oldest files** — the app would delete the user's files on
  its own.
- **A filesystem permission for the pictures and videos folders in the Flatpak** — a broader
  permission than one folder chosen in the portal, and the portable version would still write
  outside its folder unasked.
- **Recording the decision in ADR-0044** — ADR-0044 leaves it to an ADR of its own.
