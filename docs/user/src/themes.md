# Create a theme {#create-a-theme}

A theme uses one Flieder profile called `profile.theme.toml`. It contains four palettes and can
include settings just for Spurwerk. Keep the file within 512 KiB.

## Begin with the template {#template}

1. Choose *File > Themes and languages*, then *Theme template*, and a folder. Spurwerk makes the folder
   `my-theme` in it, which you can rename.
2. Open `profile.theme.toml` in a text editor. Enter a unique ID and a name. Give the folder the
   same name as the ID. Set `accent` to the colour you want for the four palettes.
3. In the Spurwerk section, enter your name under `author`. Choose a base such as `dark` or `light`.
   To change a value, remove the leading `#` and enter the value after `=`.

For a black window background, set `window` in the existing surface table.

```toml
[extensions."org.spurwerk.spurwerk".data.tokens.surface]
window = "#000000"
```

Choose *Profile default* in the settings to use your Spurwerk values. You can also select any of
the four palettes there.

## Check and install it {#check}

1. Choose *File > Themes and languages*, then *Install*, and choose your `profile.theme.toml`.
2. Read the findings for each mode. Spurwerk shows the file and line when it can identify the
   source. If the profile default uses Dark directly, both names share one warning. Correct any
   errors and try again.
3. Choose *Install*, then the theme in the settings.

A warning about contrast means that some people cannot read a text or see a line. At least 4.5 to 1 is
needed for text and 3 to 1 for symbols.

## Change it while you see it {#reload}

Find your theme under `themes` in your [data folder](data.md#content). Edit `profile.theme.toml`
there and choose *Read again* in *File > Themes and languages*. If Spurwerk finds an error, it
keeps the current look and shows the reason.

## See it everywhere {#gallery}

Choose *File > Themes and languages*, then *Gallery*. It shows every control, the marks on the plan,
throttles and all values of a theme side by side. Choose another theme or scale at the top to compare.
Both change back when you close the gallery. The safety controls there do nothing.

## Share it {#share}

Name your licence in `profile.theme.toml`. The template includes the MIT and Apache 2.0 licences.
Pack the folder into a ZIP file. Others can open it with *File > Themes and languages* and
*Install*.

## Bring it into Spurwerk {#contribute}

Spurwerk itself has only a few themes, because each one has to follow every change of the program. Write
an issue in the [project on GitHub](https://github.com/Spurwerk-HQ/Spurwerk/issues) before you prepare a
theme for it. The steps after that, with the contributor agreement, are described in
[Contributing](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md#themes).
