# Spurwerk @VERSION@
@PRE_RELEASE@
@CHANGELOG@

## Install and open it

[Install Spurwerk](https://github.com/Spurwerk-HQ/Spurwerk/blob/v@VERSION@/docs/user/src/install.md)
describes every package. Spurwerk carries no signature of a certificate authority and is not
registered with Apple:

- **Windows** may warn you when you open the installer or start the program for the first time.
- **macOS** refuses to open the app at first. Try to open it and close the message. Then open *System Settings*, *Privacy &
  Security*, go down to *Security* and choose *Open Anyway*.
- **Linux:** allow the AppImage to run with `chmod +x` before you open it.

Only go on if you downloaded the file from this page.

## Read more

The [user guide](https://spurwerk.org/guide/@VERSION@/en-GB/index.html) and the
[specifications](https://spurwerk.org/spec/index.html) of the formats for other programs are on the
website.

## Check your download

Every file comes with a signature, a file that ends in `.sigstore.json`. With
[Cosign](https://github.com/sigstore/cosign) 3.0.1 or later and the project's
[public key](https://github.com/Spurwerk-HQ/Spurwerk/blob/v@VERSION@/release-keys/cosign.pub), saved
as `cosign.pub`, check a file such as `@EXAMPLE@`:

```text
cosign verify-blob --key cosign.pub --bundle @EXAMPLE@.sigstore.json @EXAMPLE@
```

`SHA256SUMS.txt` and `SHA3-512SUMS.txt` name the checksums of all files and are signed in the same
way. On Linux:

```text
sha256sum --check --ignore-missing SHA256SUMS.txt
```

On Windows, compare the line of your file with the output of:

```text
Get-FileHash @EXAMPLE@
```

With the [GitHub CLI](https://cli.github.com/) you can also check that this repository's release
workflow built the package:

```text
gh attestation verify @EXAMPLE@ --repo Spurwerk-HQ/Spurwerk
```

The parts of every package are listed in the file with its name that ends in `.cdx.json`.

## Virus scan

What VirusTotal reported for each package. Scanners also report harmless new programs at times.

@SCAN@

## Not tested

- Screen readers and the menu bar on a Mac have not been checked by a person.
- Windows 11 version 24H2 on Arm has not been tested; the tests ran on version 25H2.
- Red Hat Enterprise Linux 10 has not been tested itself, only Rocky Linux 10, which is made to
  behave the same.

## Legal notice

Spurwerk is free software: you can redistribute it and modify it under the terms of the GNU General
Public License as published by the Free Software Foundation, either version 3 of the License, or (at
your option) any later version. It is distributed in the hope that it will be useful, but without any
warranty; without even the implied warranty of merchantability or fitness for a particular purpose.
See the [GNU General Public License](https://github.com/Spurwerk-HQ/Spurwerk/blob/v@VERSION@/LICENSE.md)
for more details. The packages also hold the licences and notices of the parts of others.
