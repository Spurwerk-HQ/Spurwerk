# Create a theme

A theme is a folder with text files. It names a theme that it is based on and sets only what should
look different, so a theme with one colour is complete.

## Begin with the template {#template}

1. Choose *File > Themes and languages*, then *Theme template*, and a folder. Spurwerk makes the folder
   `my-theme` in it, which you can rename.
2. Open `theme.toml` in a text editor. Give the theme an ID, a name, your name as its author and the
   theme it is based on, such as `dark` or `light`.
3. Open the file with what you want to change. Every value stands there with a comment that says what
   it is for. Remove the `#` before its name and write your value behind the `=`.

This makes the background of the window black:

```toml
[surface]
window = "#000000"
```

You can delete files in which you change nothing.

## Check and install it {#check}

1. Choose *File > Themes and languages*, then *Install*, and choose your `theme.toml`.
2. Spurwerk lists what it found, with file and line. Correct the errors and begin again.
3. Choose *Install*, then the theme in the settings.

A warning about contrast means that some people cannot read a text or see a line. At least 4.5 to 1 is
needed for text and 3 to 1 for symbols.

## Change it while you see it {#reload}

The installed theme is in the folder `themes` of your [data folder](data.md#content). Change the files
there and choose *Read again* in *File > Themes and languages*. If a file has an error, Spurwerk keeps
the look from before and shows the reason in the list.

## See it everywhere {#gallery}

Choose *File > Themes and languages*, then *Gallery*. It shows every control, the marks on the plan,
throttles and all values of a theme side by side. Choose another theme or scale at the top to compare.
Both change back when you close the gallery. The safety controls there do nothing.

## Share it {#share}

Pack the folder into a ZIP file and give that to others. They choose it under *File > Themes and
languages*, then *Install*. You decide on the licence: name it in `theme.toml`. The template itself is
under MIT or Apache 2.0, whose texts lie in the folder.

## Bring it into Spurwerk {#contribute}

Spurwerk itself has only a few themes, because each one has to follow every change of the program. Write
an issue in the [project on GitHub](https://github.com/Spurwerk-HQ/Spurwerk/issues) before you prepare a
theme for it. The steps after that, with the contributor agreement, are described in
[Contributing](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md#themes).
