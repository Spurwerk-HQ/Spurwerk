# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What parts cost

# An amount of money, in lists and sentences. $currency is the three-letter code of the currency, such as EUR, $amount the number, such as 12.50. The space keeps both on one line.
price = { $currency } { $amount }
# In the column with the title "Unit price", for an article without a price. Keep it short.
price-none = None
# Title of the column with the price of one part. Keep it short.
parts-price = Unit price
# Title of the column with the price of as many parts as are needed. Keep it short.
parts-cost = Total price
# Below the list of parts, once for each currency. $price is the sum with its currency.
parts-sum = Total: { $price }
# Below the list of parts, after the totals. $count is the number of lines that the totals leave out.
parts-sum-gaps = { $count ->
        [one] The total leaves out { $count } line without a price or a quantity.
       *[other] The total leaves out { $count } lines without a price or a quantity.
    }

# Paragraph above the list of parts while the user has no price for any of them. "Enter" is the key.
parts-no-prices = No price is known for these parts. Press Enter on a part to enter one, or import a price list under “Prices…” in the menu File.

## The prices that the user keeps

# Command in the menu "File" that opens this dialog.
command-prices = Prices…
# Title of the dialog, also the name of its list for screen readers.
prices-title = Prices
# Text above the list.
prices-hint = These prices are yours. They stay on this computer and serve every Project.
# Shown instead of the list while it is empty.
prices-empty = You have no prices yet. Import the price list of a shop or a maker as a CSV file, or enter a price in the panel Parts.
# Button that asks for a file with prices.
prices-import = Import…
# Button that asks for another price of the selected article.
prices-change = Change…
# Button that removes the price of the selected article at once; the next button brings it back.
prices-remove = Remove price
# Button that takes the last change of the prices back.
prices-undo = Undo
# Button that does the change of the prices again that was taken back last.
prices-redo = Redo

## The price of one article

# Title of the dialog. $brand and $number name the article, such as "Example G230".
price-title = Price of { $brand } { $number }
# Label of the field for the amount of money.
price-amount = Price of one piece
# Error below that field. $largest is the largest price.
price-no-amount = This is no price. Enter a number up to { $largest }.
# Label of the field for the currency.
price-currency = Currency
# Hint below that field. The codes are those of ISO 4217 and are not translated.
price-currency-hint = Its three letters, such as EUR, GBP or USD
# Error below that field.
price-no-currency = A currency has three letters, such as EUR.
# Button that keeps the price.
price-keep = Keep price

## What the columns of a list from a file hold

# Label of the field that says what stands between the columns of the file.
list-separator = Columns are separated by
# Choice in that field: the sign ";".
list-semicolon = Semicolon
# Choice in that field: the sign ",".
list-comma = Comma
# Choice in that field: the tab character.
list-tab = Tab
# Stands in the field for a column while none is chosen.
list-choose-column = Choose a column
# Choice in the field for the brand: the file has no column for it, because all articles have the same one.
list-one-brand = The same for all
# Label of the field for the brand that all articles of the file have.
list-brand-name = Brand of all articles
# A column without a title. $place is its place, counted from 1.
list-column = Column { $place }
# A column with its title. $place as above, $title is what stands at its top.
list-column-title = { $place }: { $title }

## What a price list would change, before it changes anything

# Title of the dialog and of the platform's dialog for the file.
price-list-title = Import prices
# Label of the field for the column with the prices.
price-list-price = Price
# Label of the field for the sign before the decimals of a price.
price-list-decimal-sign = Decimal sign
# Choice in that field: 12.50.
price-list-point = Point, as in 12.50
# Choice in that field: 12,50.
price-list-comma = Comma, as in 12,50
# Check box. Without it, such rows are left out.
price-list-unknown = Also keep unknown articles
# Hint below the check box. "Catalogue" is Spurwerk's list of articles.
price-list-unknown-hint = Their prices count once the Catalogue knows the article.
# Shown instead of the list until every field has a value.
price-list-incomplete = Say which columns hold the number and the price, and name the brand and the currency. Then you see here what would change.
# Shown when no row changes a price.
price-list-nothing = This file changes no price.
# Paragraph above the list. $count is the number of prices that are taken over.
price-list-taken = { $count ->
        [one] { $count } price is taken over.
       *[other] { $count } prices are taken over.
    }
# Paragraph above the list. $count is how many of them take the place of a price that the user has.
price-list-replaced = { $count ->
        [one] { $count } of them replaces a price that you have. It comes first in the list.
       *[other] { $count } of them replace prices that you have. They come first in the list.
    }
# Paragraph above the list. $count is the number of rows whose article is not in the Catalogue.
price-list-unmatched = { $count ->
        [one] The Catalogue does not know the article of { $count } row.
       *[other] The Catalogue does not know the articles of { $count } rows.
    }
# Paragraph above the list. $count is the number of rows that cannot be read.
price-list-unreadable = { $count ->
        [one] { $count } row cannot be read and is left out.
       *[other] { $count } rows cannot be read and are left out.
    }
# Title of the column with brand and number of the article.
price-list-article = Article
# Button that takes the prices over. $count is their number.
price-list-action = { $count ->
        [one] Take over { $count } price
       *[other] Take over { $count } prices
    }
# In the column "Result": the price takes the place of the earlier one, $price.
price-row-replaces = Replaces { $price }
# In that column: the row has other columns than the file should have. $line is its line in the file.
price-row-fields = Not readable (line { $line })
# In that column: the row names no brand. $line as above.
price-row-brand = Brand missing (line { $line })
# In that column: the row names no article number. $line as above.
price-row-number = Number missing (line { $line })
# In that column: what stands in the row is no price. $line as above.
price-row-price = No price (line { $line })
# In that column: the row states another currency than the chosen one. $line as above.
price-row-currency = Another currency (line { $line })
# In that column: the brand, number or name in the row begins like a formula, which a spreadsheet program would compute. $line as above.
price-row-formula = Formula, not a text (line { $line })
# In that column: the brand, number or name in the row has more characters than Spurwerk stores. $line as above.
price-row-long-text = Text too long (line { $line })
# In that column: the Catalogue has no such article, so the price is left out.
price-row-unknown = Unknown article, left out
# In that column: the Catalogue has no such article, but the user wants the price.
price-row-unknown-kept = Unknown article, is kept
# In that column: the article had no price.
price-row-new = New
# In that column: the user has the very same price already.
price-row-same = As before
# In that column: a later row of the file states a price for the same article.
price-row-repeated = A later row counts

## When something goes wrong

# The chosen file is no list. $file is its name.
list-other-kind = { $file } is no table that Spurwerk can read. Export the list as a CSV file.
# Title of the dialog that says that the prices stay as they were.
prices-not-changed-title = Prices not changed
# The disk is full.
prices-no-space = There is no space left on the disk. Nothing was changed.
# There would be more prices than Spurwerk can keep.
prices-too-many = These are more prices than Spurwerk can keep. Nothing was changed.
# The file with the prices cannot be written.
prices-not-written = Spurwerk cannot write your prices. Nothing was changed.
# Title of the dialog at the start of the program.
prices-unread-title = Prices not available
# The file with the prices is damaged or comes from a later version. It stays as it is.
prices-unread = Spurwerk cannot read the file with your prices. It leaves the file as it is and shows no prices.
