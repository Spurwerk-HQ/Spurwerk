# Packaging

What the packages of the desktop variant hold besides the programs, the user guide and the licences.
`cargo xtask package` puts it into the packages; the release workflow calls it.

| Path | What belongs there |
|---|---|
| `linux/org.spurwerk.spurwerk.desktop` | The launcher entry of the Linux packages, in English and German |
| `linux/org.spurwerk.spurwerk.metainfo.xml` | What software centres show about the app, under MIT (ADR-0065) |
| `linux/spurwerk.1`, `linux/spurwerk-headless.1` | The manual pages of the programs |
| `linux/spurwerk.spec` | The template of the spec file of the RPM package (ADR-0037) |
| `linux/org.spurwerk.spurwerk.json` | The manifest of the Flatpak with its permissions (ADR-0014 rule 3) |
| `linux/rpmlint.toml` | The messages of `rpmlint` that are accepted for that package, each with its reason |
| `windows/spurwerk.wxs` | The installer for Windows as WiX source: folders, Start menu, dialogs and the `PATH` helper (ADR-0043) |
| `components.json` | The parts of the packages that Cargo does not know, for their SBOMs (O-46) |
| `release-notes.md` | The template of the release notes |
| `linux/copyright` | Who holds which rights in the Linux packages, in Debian's machine-readable form |

The app bundle for macOS has no file here: `xtask/src/package/app_bundle.rs` writes its properties.

The icons come from [`branding/`](../branding/README.md), the guide from
[`docs/user/`](../docs/user/README.md).
