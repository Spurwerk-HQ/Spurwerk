# Articles of track {#articles-of-track}

An article is a product, such as a straight, a curve or a turnout of one maker. The Catalogue holds
the articles you can plan with. It belongs to this computer and serves all your Projects.

## Import articles from other programs {#import}

Spurwerk reads articles from the parameter files of XTrackCAD and from plans of AnyRail.

1. Choose *File > Imported articles…*, then *Import…*, and choose a file.
2. Look at the list. It shows every article that comes in, with its kind and its measures. Entries that are
   left out stand first, with the reason. Buildings and vehicles are not imported.
3. Choose *Import*. Until then nothing has changed.

This version asks for the path of the file; see [Projects](projects.md#files).

The panel *Catalogue* then lists the articles. [Place articles](plan.md#place) says how to lay them.

### Parameter files of XTrackCAD {#parameter-files-of-xtrackcad}

XTrackCAD brings parameter files with the track of many makers. If it is installed on your computer,
Spurwerk can read them. The files have the ending `.xtp` and are in the folder `params` of XTrackCAD.
Articles that you made in XTrackCAD yourself are in a file with the ending `.cus`; Spurwerk reads that one, too.
The list tells the line of each entry that is left out. If a file names another one, import that file as well.

### Plans of AnyRail {#plans-of-anyrail}

A plan of AnyRail with the ending `.any` holds the shape of all its track. Each article in it comes in once, with
its number and the short name of its library in place of the maker. Three things are left out:

- flexible track, because it has no shape of its own;
- an article whose pieces have different shapes in the plan, for example because one of them was cut;
- every article of an older plan that does not name its scale.

If a plan holds only a cut piece of an article, Spurwerk cannot tell. Compare the measures in the list with those
of the maker.

### Terms of these files {#terms-of-these-files}

**What you may do with these files:** their authors decide that, not Spurwerk. Reading a file from your own
installation for your own layout is what it is made for. Spurwerk keeps what it read on your computer and puts no
article from it into a Project. Before you pass such a file on or publish it, read its licence.

## Look at an article {#details}

*Details…* above the list shows everything that is known about the current article: its numbers, its
track system and every measure with its source and the day on which it was checked.

- *Confirmed* means that a second look confirmed the value.
- *Provisional* means that the confirmation is still to come. Measure the piece before you rely on it.
- *Not known* means that no source states the value.
- *Does not apply* means that such an article cannot have the value.

An article from another program names no sources.

## Remove imported articles {#remove}

*File > Imported articles…* lists every data set with its program and the number of its articles.
*Remove data set* takes the selected one out of the Catalogue. Every Project then shows its pieces from
it as placeholders. *Undo removal* brings the data set back, and *Undo import* takes the last import
back, until you close Spurwerk.

If you import a newer version of a file, the older one stays in the list as *Earlier version*. The
Projects planned with it still need it.

## Articles are missing {#missing}

A Project only refers to articles from other programs; it does not contain their track. If you open
it on another computer, the pieces show as placeholders, and Spurwerk names the data sets that are
missing. Import the same files there, and the track appears.

A placeholder is a crossed square at the place of the piece. Dashed lines lead from it to the track that
it joins. You can move and delete it like track.

A Project uses every article in one version only. If it uses a version that this computer does not have,
the panel *Catalogue* says so and places no more of that article until you import that version.

## Update articles in a Project {#update}

A Project keeps the articles as they were when you placed them, even if the Catalogue changes later.
To take over what the Catalogue holds now, choose *File > Update articles…*:

1. Choose all articles or one of them.
2. Look at the list. Joints that would come apart stand first, then every value that changes, with what
   the Project and the Catalogue say.
3. Choose *Update*. Until then nothing has changed, and *Edit > Undo* takes the update back.

The pieces stay where they are. Join track that came apart as described in
[Join and cut track](plan.md#join). If a piece of a chosen article is locked, nothing is updated; unlock it
first. An article that the Catalogue does not hold stays as it is in the Project.
