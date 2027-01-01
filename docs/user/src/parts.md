# Parts for the layout {#parts-for-the-layout}

The panel *Parts* in the workspace *Build* lists what the track plan needs. It always matches
the plan. *Parts for* limits the list to one layer or to the track that is selected in the plan; joints
with other track do not count then.

| Row | How it is counted |
|---|---|
| Track of an article | One for each piece on the plan |
| Flex track | As many as you need to buy. Spurwerk cuts the longest pieces first and uses the rests |
| Track without an article | Only its length, because nothing says yet what it is made of |
| Rail joiner | One for each rail at a joint, for each track system |
| Insulated rail joiner | One for each rail that an insulated joint interrupts, for each track system |

*Track laid* says how much of a flex track lies on the plan. The quantity is *Unknown* if the length in
which the track is sold is not known. Buy a little more than the list says, because a cut may go wrong.

The number of a rail joiner is *Unknown* if the Catalogue does not know which one the maker sells.
*System unknown* stands for joints of track from different systems, of imported track and of track without
an article.

Many makers already fit rail joiners to their track. Then you need fewer than the list says.

You can print the list or write it as a file: [Print and export](export.md).

## Prices {#prices}

*Unit price* and *Total price* show what the parts cost, if you have a price for them. Above the list you
see the total for each currency. It also says how many rows the total leaves out, because their price or
quantity is not known.

The prices are yours. They stay in your [data folder](data.md) and serve every Project. A Project that you
give away holds no prices, but a parts list that you print or export shows them.

### Enter a price {#enter-a-price}

Select a part in the panel *Parts* and press Enter, or double-click it. Enter the price of one piece and the
three letters of the currency, such as EUR. *Remove price* takes the price away again.

*File > Prices…* lists all your prices. There you can change and remove them, and undo your last changes
until you quit Spurwerk.

### Import a price list {#import-a-price-list}

Spurwerk reads price lists as CSV files. Many shops offer them, and every spreadsheet program can write them.

1. Choose *File > Prices…* and then *Import…*.
2. Choose the file.
3. Check what Spurwerk recognised: the sign between the columns, the columns with brand, number and price,
   the decimal sign and the currency. If the file has no column for the brand, choose *The same for all* and
   enter the brand.
4. Look at the preview. Prices that would replace one of yours come first, with your present price.
5. Press the button that names the number of prices.

Nothing changes before the last step. A price finds its article under its present number and under each of
its former ones. Rows with an article that the Catalogue does not know are left out unless you mark
*Also keep unknown articles*. If the file names an article twice, the later row counts.

Rows whose brand or number is a formula, such as one that begins with =, are left out as well. A spreadsheet
program would compute it when you open a list that Spurwerk writes.

## A parts list from a file {#file}

You can open a parts list that you have as a CSV file, such as a list of the track that you own or the
basket of a shop. You see it beside the parts of the plan and can compare both. Neither the plan nor the
Project changes.

1. Choose *File > Import parts list…* and then the file.
2. Check what Spurwerk recognised: the sign between the columns and the columns with brand, number,
   quantity and name. If the file has no column for the brand, choose *The same for all* and enter the
   brand.
3. Look at the preview. Rows that cannot be read come first, with the reason.
4. Press the button that names the number of articles.

The list opens in the panel *Parts from a file* in the workspace *Build*. An article that Spurwerk does
not know stays in it with the text of the file. If the file names an article more than once, the quantities
are added. Where the file gives no quantity, it is *Unknown*. Rows with a formula as brand, number or name
are left out, as in a [price list](#prices), and so are rows with a text that is too long.

*Show > Comparison with the plan* says for each article how many the plan needs, how many the file holds and
what is missing or left over. An article counts under each of its former numbers. Parts without an article
number cannot be compared.

You can print and export the list and the comparison while the list is open. *Close list* puts it away; it
also closes when you quit Spurwerk.
