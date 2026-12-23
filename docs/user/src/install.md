# Install Spurwerk

## What you need {#requirements}

The portable version runs on 64-bit Windows, on x86-64 and on arm64 processors. It needs no
administrator rights. Installers for Windows, Linux and macOS are not available yet.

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

The driver of your graphics card may keep files of its own for every program that it draws, usually
in your user profile. Spurwerk cannot remove them.
