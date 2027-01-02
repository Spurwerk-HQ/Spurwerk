# Install Spurwerk {#install-spurwerk}

## What you need {#requirements}

The installer and the portable version for Windows run on 64-bit Windows, on x86-64 and on arm64
processors. They need no administrator rights.

The AppImage is one file that runs on Debian 13, Ubuntu 26.04, Red Hat Enterprise Linux 10 and Rocky
Linux 10, on the same processors. It needs no installation and no administrator rights.

The Flatpak runs on the same systems and processors and on other Linux distributions with Flatpak. It
brings what it needs, except for the runtime that Flatpak downloads from Flathub.

The app for macOS runs on macOS 26 and later, on Macs with Apple Silicon.

The DEB package runs on Debian 13 and Ubuntu 26.04, the RPM package on Red Hat Enterprise Linux 10
and Rocky Linux 10, on the same processors. Installing them needs administrator rights.

## Install Spurwerk on Windows {#msi}

1. Download the installer for your processor, a file that ends in `.msi`: `x86_64` for most
   computers, `aarch64` for Windows on Arm.
2. Open it and follow its steps. It installs Spurwerk for your account only.
3. Start Spurwerk from the Start menu, or with `spurwerk` in a terminal that you open afterwards.

The installer carries no signature of a certificate authority. Windows may therefore warn you when you
open it. Only go on if you downloaded the file from the project's own release page.

To update Spurwerk, open the installer of the newer version. Your data stays as it is. An older
version does not replace a newer one.

To remove Spurwerk, use Windows' list of installed apps. Spurwerk then asks which data it deletes and
offers a backup first, as [Delete your data](data.md#remove) describes. If you choose *Cancel* there,
Spurwerk is removed and your data stays.

A pre-release installs beside a release, with a folder and an entry in the Start menu of its own. If
both are installed, `spurwerk` in a terminal starts the one you installed last.

### What stays in the registry {#msi-registry}

The installer adds the program's folder to your `PATH`, the list of folders in which a terminal looks
for programs, and removes it with the program. If the folder was in the list before, it stays there.
So that the list is exactly the same afterwards, the installer notes the values before and after its
last change in the registry, below `HKEY_CURRENT_USER\Software\Spurwerk-Installer`, for a pre-release
below `HKEY_CURRENT_USER\Software\SpurwerkPrerelease-Installer`. These notes stay when you remove
Spurwerk.

### Install without questions {#msi-unattended}

In a terminal in the folder with the installer:

```text
msiexec /i Spurwerk-<version>-x86_64.msi /qn
```

With `/x` instead of `/i`, the same command removes Spurwerk **and deletes your data** without a
question. To keep the data, add `SPURWERK_KEEP_DATA=1`. Data folders that you chose with `--data-root` or
`SPWK_DATA_ROOT` always stay. If Spurwerk cannot delete the data, for example because a program uses it,
nothing is removed and the command ends with an error.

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

## Install Spurwerk on macOS {#macos}

1. Download the ZIP file whose name ends in `-aarch64.zip`, without the word `portable`.
2. Open it in the Finder if your browser has not unpacked it already.
3. Drag *Spurwerk* into the folder *Applications* and start it from there.

Spurwerk is not registered with Apple, so macOS refuses to open it the first time. Only go on if you
downloaded the file from the project's own release page:

1. Close the message.
2. Open *System Settings*, then *Privacy & Security*, and go down to *Security*.
3. Choose *Open Anyway* beside the name of Spurwerk and confirm it. The button is there for about an
   hour after you tried to start the app.

macOS remembers this for the version that you installed.

To update Spurwerk, quit it and drag the newer version into *Applications* in the same way. To remove
it, move *Spurwerk* from *Applications* to the bin. Your data stays in the
[data folder](data.md#where).

The program without a window is inside the app:

```text
/Applications/Spurwerk.app/Contents/MacOS/spurwerk-headless
```

## Use the AppImage on Linux {#appimage}

1. Download the file for your processor: `x86_64` for most computers, `aarch64` for computers with
   an Arm processor.
2. Allow your computer to run it. A browser saves it without that permission, and the file manager
   then does nothing when you open the file. In a terminal in the folder with the file:

   ```text
   chmod +x Spurwerk-*.AppImage
   ```

3. Open the file in the file manager, or start it in the terminal.

To update Spurwerk, download the new file and delete the old one. To remove Spurwerk, delete the
file. Your data stays in the [data folder](data.md#where).

### If it does not start {#appimage-fuse}

The AppImage needs FUSE 3. If a message says that no suitable `fusermount` was found, install the
package `fuse3`: with `sudo apt install fuse3` on Debian and Ubuntu, with `sudo dnf install fuse3` on
Red Hat Enterprise Linux and Rocky Linux.

Without FUSE, start it in a terminal with an option that unpacks it first:

```text
./Spurwerk-*.AppImage --appimage-extract-and-run
```

This leaves a folder whose name begins with `appimage_extracted_` in the folder for temporary files,
usually `/tmp`. You can delete it once you have quit Spurwerk.

### Keep your data beside the file {#appimage-portable}

Create an empty file named `spurwerk.portable` beside the AppImage. Spurwerk then keeps your data in
the folder `spurwerk-data` beside it, for example on a USB drive, and a newer AppImage in the same
place finds it again.

The drive needs a file system from which Linux starts programs, such as exFAT, NTFS or ext4. From a
drive with FAT32 the AppImage does not start.

## Install the Flatpak on Linux {#flatpak}

1. Install Flatpak if your distribution does not bring it, on Debian and Ubuntu with
   `sudo apt install flatpak`.
2. Download the file for your processor: `x86_64` for most computers, `aarch64` for computers with
   an Arm processor.
3. Open a terminal in the folder with the file and install it for your account. With a newer version,
   the same command updates Spurwerk:

   ```text
   flatpak install --user --or-update ./Spurwerk-*.flatpak
   ```

4. Start Spurwerk from the menu of your desktop, or with `flatpak run org.spurwerk.spurwerk`.

Spurwerk runs in a sandbox and reaches only the files that you choose in its dialogs. It keeps this
access when you start it again.

The program without a window:

```text
flatpak run --command=spurwerk-headless org.spurwerk.spurwerk
```

A pre-release installs beside a release. If both are installed, add `--branch=beta` after
`flatpak run` to start the pre-release and `--branch=stable` to start the release.

### If the user guide stays empty {#flatpak-guide}

A browser that is a Flatpak or a Snap itself, such as the Firefox of Ubuntu, sees only the first page
of the guide in the Flatpak and in the AppImage, which leads nowhere there. Use another browser or
the DEB package.

### Remove the Flatpak {#remove-flatpak}

This removes Spurwerk with your data:

```text
flatpak uninstall --user --delete-data org.spurwerk.spurwerk
```

Without `--delete-data` your data stays. The list of the files that you opened, which your desktop
keeps for the sandbox, stays in both cases.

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

## Install the RPM package on Red Hat Enterprise Linux and Rocky Linux {#rpm}

1. Download the package for your processor: `x86_64` for most computers, `aarch64` for computers with
   an Arm processor.
2. Open a terminal in the folder with the package and install it. With a newer version, the same
   command updates Spurwerk:

   ```text
   sudo dnf install ./spurwerk-*.rpm
   ```

3. Start Spurwerk from the menu of your desktop, or with `spurwerk` in a terminal.

On a computer without a desktop, add `--setopt=install_weak_deps=False` to the command. There you use
`spurwerk-headless`, the program without a window.

To remove the package, use `sudo dnf remove spurwerk`. This leaves the data folder of every user, as
with the DEB package.

## What Spurwerk cannot remove {#leftovers}

The driver of your graphics card may keep files of its own for every program that it draws, usually
in your user profile, on Linux in `~/.cache/mesa_shader_cache`. Spurwerk cannot remove them.
