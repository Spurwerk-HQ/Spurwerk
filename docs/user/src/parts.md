# Parts for the layout

The panel *Parts* in the workspace *Build* lists what the track plan needs, on all its layers. It always
matches the plan.

| Row | How it is counted |
|---|---|
| Track of an article | One for each piece on the plan |
| Flex track | As many as you need to buy. Spurwerk cuts the longest pieces first and uses the rests |
| Track without an article | Only its length, because nothing says yet what it is made of |
| Rail joiner | One for each rail at a joint |
| Insulated rail joiner | One for each rail that an insulated joint interrupts |

*Track laid* says how much of a flex track lies on the plan. The quantity is *Unknown* if the length in
which the track is sold is not known. Buy a little more than the list says, because a cut may go wrong.

Many makers already fit rail joiners to their track. Then you need fewer than the list says.

## Export the list {#export}

1. Choose *File* › *Export…*.
2. Choose the parts list for spreadsheets or for programs.
3. Choose *Choose file…* and give the file a name.

The Project itself stays as it is. A Project that is open as read-only cannot be exported, because parts
of it may be missing.

The list for spreadsheets is a CSV file. Import it instead of opening it with a double click, so that
article numbers keep their zeros and decimal points stay what they are:

- **Microsoft Excel:** Choose *Data* › *From Text/CSV*, then the file and the delimiter *Comma*. Choose
  *Transform Data*. Right-click the heading *number* and choose *Change Type* › *Text*. Right-click
  *track laid (mm)*, choose *Change Type* › *Using Locale*, then *Decimal number* and *English (United
  Kingdom)*.
- **LibreOffice Calc:** Open the file. In the dialog *Text Import*, choose the character set *Unicode
  (UTF-8)*, the language *English (UK)* and the separator *Comma*. Click the column *number* and set its
  type to *Text*.

The list for programs is a JSON file. Its
[description](https://github.com/Spurwerk-HQ/Spurwerk/tree/main/docs/spec/parts-list/1) is part of the
source code of Spurwerk.
