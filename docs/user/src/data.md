# Your data

## Where your data is {#where}

Spurwerk keeps everything it stores for you in one folder, the data folder.

| Version | Data folder |
|---|---|
| Portable version for Windows | `spurwerk-data`, beside the program |
| Windows | `%LOCALAPPDATA%\Spurwerk` |
| macOS | `~/Library/Application Support/org.spurwerk.spurwerk` |
| Linux | `$XDG_DATA_HOME/spurwerk`, usually `~/.local/share/spurwerk` |

## What is in the data folder {#content}

| Folder | Content |
|---|---|
| `settings` | Language, theme, scale, shortcuts and the arrangement of the windows |
| `languages` | Language packs that you added |
| `themes` | Themes that you added |
| `autosave` | Earlier versions of your Projects |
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

## Back up your data {#backup}

A backup is one file with your data. You can restore it on any computer, whatever its system, and
between the installed and the portable version.

1. Choose *File > Back up data…*.
2. Choose the parts of your data. Below them are the Projects that you used last; *Add the Projects of
   a folder…* adds those of another folder, without its subfolders.
3. Choose *Choose file and save…* and a place for the file. Take another disk if you can, so that you
   still have the backup if this one fails.

Projects go into the backup as you last saved them. The place cannot be in the data folder.

A backup leaves out:

- passwords and keys,
- the folders that you chose with `--data-root`,
- the earlier versions of your Projects, the logs and other files that Spurwerk makes by itself,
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
4. Your settings, articles, prices, languages and themes are replaced when Spurwerk starts next. Choose
   *Quit now* and start it again.

If the restored data is not what you wanted, choose *File > Restore data…* again and *Undo the last
restore*. Spurwerk keeps the data that the last restore replaced until you restore something else.
Projects are not part of that: delete the restored files yourself.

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

## If something cannot be read {#problems}

If the settings or a pack cannot be read, Spurwerk starts anyway and lists the problems in a dialog.
It keeps the damaged file, so nothing is lost. The folder `logs` holds the details.
