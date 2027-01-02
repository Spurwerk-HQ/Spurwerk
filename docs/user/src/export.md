# Print and export {#print-and-export}

*File* › *Export…* writes the track plan or the parts list as a file for paper, for other people or for
other programs. The Project itself stays as it is. A Project that is open as read-only cannot be
exported, because parts of it may be missing.

1. Choose *File* › *Export…*.
2. Choose under *What to export* the track plan or the parts list.
3. Choose the format. The preview shows each page as it will print.
4. Choose *Choose file…* and give the file a name.

When the file is written, a message at the lower right says so. It goes by itself after a few seconds.

| Format | For | Holds |
|---|---|---|
| PDF | Printing and passing on | Track plan or parts list, with a structure that screen readers follow |
| SVG | Drawing programs and web pages | Track plan |
| PNG | Web pages, messages and photo prints | Track plan as a picture |
| CSV | Spreadsheets | Parts list |
| JSON | Other programs | Parts list |
| OMRIF | Other programs for planning and running a layout | The track with its joints, heights and insulated sections |

To print, write a PDF and print it from your PDF viewer. Choose there the size *100 %* or *Actual size*, so
that the scale on the paper is right.

## Paper and scale {#paper}

For PDF, SVG and PNG, *Document colours* sets the colours of the preview and the file. The default is
*Dark (screen)*. Choose *Light (paper)* for printing. Both have a high contrast option. The track plan
keeps its white background and scale in every edition.

Choose the size and the orientation of the paper. For the track plan, *Scale* starts with the
largest scale in which the whole plan fits on one page. The plan shows all visible layers, its
dimensions, the grid and a legend. If several layers are visible, each has a number, on the plan and in
the legend, so that you can tell them apart without colour.

A PDF can also hold a plan that is larger than its paper. Choose a larger scale; it says how many pages
it needs, such as *1:5 on 7 pages*. The first page is an overview that shows where each part belongs. To
put the parts together:

1. Print all pages at *100 %*.
2. Cut one of two neighbouring parts off at its frame.
3. Lay it on the other so that the crosses meet. The number beside a cross is that of the part that
   belongs there.
4. Glue the parts.

SVG and PNG hold one page. Choose larger paper for them if you need a larger scale. For a PNG, choose also
the *Size of the picture*. The largest is sharp enough to print, the smallest makes the smallest file.

A letter behind an article number, such as *(A)*, means that the article comes from the files of another
program. The legend names it. A crossed square stands for a piece whose article is
[missing on your computer](articles.md#missing).

Lines, shapes and texts that you drew on the plan are part of it. Texts keep their size to scale but are
never too small to read. A PDF gives each note a number on the plan and lists the texts of the notes
below it, followed by the images that you attached to them. If you do not want the images, switch *Images
of the notes* off. SVG and PNG hold only one page and leave the notes out.

For a black and white proof, choose *Light with high contrast* and switch *Layers in their colours* off.
All track then appears in black. For a PDF, also switch *Images of the notes* off.

## The track for other programs {#omrif}

OMRIF, the *Open Model Railroad Interchange Format*, is made to pass track on between programs. The file has
the ending `.omrif`. Another program sees each piece with its shape, its joints, its height, whether it is
hidden or on a bridge, and which track an insulated joint separates.

The format cannot hold everything. In place of the preview, the dialog lists what your Project loses in the
file, such as the articles, the layers and the drawings. So keep your Project as well; the file does not
replace it.

## The title {#title}

A PDF needs a title, because screen readers read it first. If your Project has none yet, the dialog asks
for it, and the Project keeps it. You can change it later under *File* › *Project settings…*.

If the title above a track plan needs more than one line, enter a *Short sheet title*.
The preview shows the new title. The file keeps the full Project name in its metadata.
The short title applies only to this export. The scale stays the same.

## Images and language {#images}

Someone who does not see an image needs words for it. The dialog asks for a description of every image that
has none. If an image tells nothing, tick *Only decoration* instead. A PDF is written only when each image
has one or the other. The Project keeps what you enter, so you are asked only once.

*Language of the file* sets the language of everything that Spurwerk writes itself, such as headings and
the names of articles. Your own texts stay as they are.

## Data inside a PDF {#data}

A parts list as PDF can hold its data as well. Choose under *Data in the file* the format *CSV for
spreadsheets* or *JSON for programs*. The PDF looks the same. PDF viewers list the data as an attachment
that you can save.

## The parts list in a spreadsheet {#spreadsheet}
The list for spreadsheets is a CSV file. Import it instead of opening it with a double click, so that
article numbers keep their zeros and decimal points stay what they are:

- **Microsoft Excel:** Choose *Data* › *From Text/CSV*, then the file and the delimiter *Comma*. Choose
  *Transform Data*. Right-click the heading *number* and choose *Change Type* › *Text*. Right-click
  *track laid (mm)*, choose *Change Type* › *Using Locale*, then *Decimal number* and *English (United
  Kingdom)*.
- **LibreOffice Calc:** Open the file. In the dialog *Text Import*, choose the character set *Unicode
  (UTF-8)*, the language *English (UK)* and the separator *Comma*. Click the column *number* and set its
  type to *Text*.

If an entry looks like a formula, such as a name that begins with =, the dialog names it before you choose
the file. Spurwerk writes the entry unchanged, but a spreadsheet program could execute it. Import its column
as text too, as shown for the column *number*, and do not open the file with a double click.

The list for programs is a JSON file. Its
[description](https://github.com/Spurwerk-HQ/Spurwerk/tree/main/docs/spec/parts-list/1) is part of the
source code of Spurwerk.
