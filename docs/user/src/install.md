# Install Spurwerk

## What you need {#requirements}

The portable version runs on 64-bit Windows, on x86-64 and on arm64 processors. It needs no
administrator rights.

The DEB package runs on Debian 13 and Ubuntu 26.04, on the same processors. Installing it
needs administrator rights. Installers for Windows, macOS and other Linux distributions are not
available yet.

## Use the portable version on Windows {#portable}

1. Download the ZIP file for your processor: `x86_64` for most computers, `aarch64` for Windows on
   Arm.
2. Unpack it into a folder in which you may write, such as a folder on a USB drive. Do not start
   Spurwerk from inside the ZIP file, because it could not keep your data there.
3. Open the folder `Spurwerk` and start `spurwerk.exe`.

The program carries no signature of a certificate authority. Windows may therefore warn you at the
first start. Only go on if you downloaded the file from the project's own release page.

The portable version keeps your settings beside the program, in the folder `spurwerk-data`. It
writes nothing to the Windows registry.

## Update the portable version {#update}

1. Quit Spurwerk.
2. Unpack the new version into the same place, and let it replace the files.

Your data in `spurwerk-data` stays as it is.

## Remove the portable version {#remove}

Quit Spurwerk and delete the folder `Spurwerk`. If you want to keep your settings, copy the folder
`spurwerk-data` first.

## Install the DEB package on Debian and Ubuntu {#deb}

1. Download the package for your processor: `amd64` for most computers, `arm64` for computers with
   an Arm processor.
2. Open a terminal in the folder with the package and install it. With a newer version, the same
   command updates Spurwerk:

   ```text
   sudo apt install ./spurwerk_*.deb
   ```

3. Start Spurwerk from the menu of your desktop, or with `spurwerk` in a terminal.

On a computer without a desktop, add `--no-install-recommends` to the command. There you use
`spurwerk-headless`, the program without a window.

## Remove the DEB package {#remove-deb}

```text
sudo apt remove spurwerk
```

This leaves the data folder of every user, because a package cannot know whether you still need it.
Delete it yourself if you do not; [Your data](data.md#where) says where it is.

## What Spurwerk cannot remove {#leftovers}

The driver of your graphics card may keep files of its own for every program that it draws, usually
in your user profile. Spurwerk cannot remove them.
