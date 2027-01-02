# Your data {#your-data}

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

## Back up your data {#backup}

A backup is one file with your data. You can restore it on any computer, whatever its system, and
between the installed and the portable version.

1. Choose *File > Back up data…*.
2. Choose the parts of your data. Below them are the Projects that you used last; *Add the Projects of
   a folder…* adds those of another folder, without its subfolders.
3. Choose *Choose file and save…* and a place for the file. Take another disk if you can, so that you
   still have the backup if this one fails.

Projects and the Collection go into the backup as you last saved them. The place cannot be in the data
folder.

A backup leaves out:

- passwords and keys,
- the folders that you chose with `--data-root`,
- the earlier versions of your Projects and of the Collection, the logs and other files that Spurwerk makes by itself,
- files whose names other systems do not allow; Spurwerk names them.

It does hold the paths of your Projects and the names of computers in your settings. Think of that
before you give a backup to someone.

A backup holds at most 10,000 files and 4 GB, and no file larger than 256 MB.

## Restore your data {#restore}

1. Choose *File > Restore data…* and then *Choose a backup…*.
2. Spurwerk checks every file in the backup and shows what it holds. If something is damaged, Spurwerk
   says what, and changes nothing.
3. Choose what you want back, and *Restore*. For Projects you then choose a folder. If it has a Project
   with the same name, you can keep that one, or restore the other and give yours a number after its
   name.
4. Your settings, Collection, articles, prices, languages and themes are replaced when Spurwerk starts
   next. Choose *Quit now* and start it again.

If the restored data is not what you wanted, choose *File > Restore data…* again and *Undo the last
restore*. Spurwerk keeps the data that the last restore replaced until you restore something else.
Projects are not part of that: delete the restored files yourself.

If Spurwerk says at the start that it could not finish restoring your data, another program still uses a
file in the data folder, such as a virus scanner or a sync program. Close it and start Spurwerk again.
Your data is safe until then.

Update Spurwerk first if it says that a newer version made the backup.

## Move to another computer {#move}

1. Back up all your data and Projects on the old computer.
2. Install Spurwerk on the new one and start it.
3. Restore the backup there.
4. Enter passwords again where Spurwerk asks for them.

You can also copy the data folder. Quit Spurwerk before you do; only one running program can use the
folder at a time.

A newer version takes over the data of an older one. An older version does not change data that a
newer one wrote.

## Delete your data {#remove}

If you remove an installed Spurwerk from Windows, it asks about your data itself, in the window that
step 2 describes. With every other version, delete your data before you remove the program:

1. Choose *File > Remove all Spurwerk data…*. Spurwerk closes and opens a small window.
2. Choose what is deleted. The data of this version is ticked. Data folders that you chose with
   `--data-root` or `SPWK_DATA_ROOT` are listed too, but not ticked, because another computer may use them.
3. Choose *Back up the chosen data first…* if you may need it again. Each folder becomes a file of its
   own. If a backup fails, nothing is deleted.
4. Choose *Delete*. Spurwerk then says what it deleted, and what it left and why.

Files that you put into a data folder yourself are deleted with it. Project files outside these folders
stay. Your Collection and all earlier versions are deleted.

What remains is the program itself:

| Version | Last step |
|---|---|
| Portable version for Windows | Delete the folder with the program |
| Flatpak | `flatpak uninstall --delete-data` with the name of the app |
| AppImage | Delete the file |
| DEB or RPM package | Remove the package; every user of the computer deletes their data first |

In a script, `spurwerk --remove-data-unattended` deletes the data of this version without a question.
It leaves the data folders that you chose and names them. It ends with an error if a folder is in use.

## Data of other pre-releases {#pre-releases}

Until version 1.0, each version of Spurwerk keeps its data in a folder of its own and does not take
over that of another. If Spurwerk finds data of other versions when it starts, it offers to delete it.
Nothing is ticked, and you can back the data up first.

If you do not want to be asked, clear *Ask again at the next start*. You can turn the question on again
in the settings, on the page *General*.

## If something cannot be read {#problems}

If the settings or a pack cannot be read, Spurwerk starts anyway and lists the problems in a dialog.
It keeps the damaged file, so nothing is lost. The folder `logs` holds the details.
