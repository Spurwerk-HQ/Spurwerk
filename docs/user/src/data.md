# Your data

## Where your data is {#where}

Spurwerk keeps everything it stores for you in one folder, the data folder.

| Version | Data folder |
|---|---|
| Portable version for Windows | `spurwerk-data`, beside the program |
| AppImage with the file `spurwerk.portable` beside it | `spurwerk-data`, beside the AppImage |
| Windows | `%LOCALAPPDATA%\Spurwerk` |
| macOS | `~/Library/Application Support/org.spurwerk.spurwerk` |
| Flatpak | `~/.var/app/org.spurwerk.spurwerk/data/spurwerk` |
| Linux, other packages | `$XDG_DATA_HOME/spurwerk`, usually `~/.local/share/spurwerk` |

## What is in the data folder {#content}

| Folder | Content |
|---|---|
| `settings` | Language, theme, scale, shortcuts and the arrangement of the windows |
| `languages` | Language packs that you added |
| `themes` | Themes that you added |
| `autosave` | Earlier versions of your Projects and of your Collection |
| `collection` | Your [vehicles](collection.md) |
| `catalogue` | Articles that you imported |
| `prices` | Your prices |
| `logs` | What the program noted about problems, for example a file it could not read |

## Use another folder {#other}

Start Spurwerk with the option `--data-root` and the path of the folder:

```text
spurwerk --data-root D:\Railway\spurwerk-data
```

Instead of the option you can set the environment variable `SPWK_DATA_ROOT`. The option goes before
the variable. The folder must be missing, empty or a data folder of Spurwerk already, so that no
other files are mixed with it.

The Flatpak reaches such a folder only after you allow it, with
`flatpak override --user --filesystem=<folder> org.spurwerk.spurwerk`.

## Move or save your data {#move}

Quit Spurwerk before you copy or move the data folder. Only one running program can use it at a
time.

A newer version takes over the data of an older one. An older version does not change data that a
newer one wrote.

## If something cannot be read {#problems}

If the settings or a pack cannot be read, Spurwerk starts anyway and lists the problems in a dialog.
It keeps the damaged file, so nothing is lost. The folder `logs` holds the details.
