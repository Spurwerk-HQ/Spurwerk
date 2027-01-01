# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Themes and languages: adding, checking and removing packs of the user

# Command in the menu "File" that opens this dialog.
command-packs = Themes and languages…
# Title of the dialog, also the name of its list for screen readers.
packs-title = Themes and languages
# Above the list of personal packs. Keep the two file names unchanged.
packs-profile-hint = Choose a ZIP file, or choose profile.theme.toml or language.toml in a folder. Spurwerk shows what it found before it installs anything.
# Shown instead of the list while it is empty.
packs-empty = No theme and no language is added yet.
# Title of the column with the name of the theme or language.
packs-name = Name
# Title of the column that says whether it is a theme or a language.
packs-kind = Kind
# Title of the column with the version that the author gave it.
packs-version = Version
# Title of the column that says whether it is used.
packs-state = State
# In that column: it cannot be used. The reason stands below the list.
packs-refused = Not used
# Below the list, for a selected theme or language that cannot be used. $cause is a technical description in English.
packs-refusal = It is not used: { $cause }
# In that column: its files were changed and are faulty now, so the state from before is still used.
packs-outdated = Earlier state
# Below the list, for such a selected theme or language. $cause is a technical description in English.
packs-kept = Its files can no longer be used, so Spurwerk keeps what it read before until you close it: { $cause }
# Button that asks for a file and then shows what is in it.
packs-install = Install…
# Button that removes the selected theme or language after a question.
packs-remove = Remove…
# Text above the three buttons for people who make themes or translate.
packs-authors = To make your own, begin with a template. After changing files in the data folder, read them again.
# Button that writes files for a new theme into a new folder.
packs-theme-template = Theme template…
# Button that writes files for a new translation into a new folder.
packs-language-template = Language template…
# Button that reads all themes and languages from the data folder again.
packs-reload = Read again

# In the column "Kind".
pack-theme = Theme
# In the column "Kind".
pack-language = Language

# Title of the dialog that asks for a file with a theme or a language.
pack-choose-title = Install a theme or a language
# The kind of file in that dialog.
pack-file-kind = Themes and languages

# Title of the dialog that shows what was found in a theme or language before it is installed.
pack-report-title = Theme or language found
# Text in that dialog. $name is the name of the theme, $version its version, such as 1.0.0.
pack-new-theme = Theme { $name }, version { $version }.
# Text in that dialog. $name is the name of the language in itself, $version the version of its texts.
pack-new-language = Language { $name }, version { $version }.
# Text in that dialog when the theme is installed already. $old is the installed version, $version the one in the file.
pack-other-theme-version = Theme { $name }. Version { $version } takes the place of version { $old }.
# Text in that dialog when the language is installed already. $old is the installed version, $version the one in the file.
pack-other-language-version = Language { $name }. Version { $version } takes the place of version { $old }.
# Text in that dialog when the files are too faulty. The list below says why.
pack-unusable = This cannot be installed until its errors are corrected.
# Text in that dialog when nothing is wrong.
pack-without-findings = Nothing is wrong with it.
# Button that installs it.
pack-install = Install
# Button that installs it in place of the version that is there.
pack-replace = Replace

# Name of the list of everything that is wrong, for screen readers.
pack-findings = What the check found
# Title of the column that says how much it matters: error, warning or note.
pack-finding-weight = Kind
# Title of the column with the file and the line.
pack-finding-place = Place
# Title of the column that says what is wrong.
pack-finding-text = Finding
# In the column "Kind" of the findings: it cannot be installed.
pack-error = Error
# In the column "Kind" of the findings: it can be installed, but something looks or reads wrong.
pack-warning = Warning
# In the column "Kind" of the findings: nothing is wrong, but something is left to do.
pack-note = Note
# In the column "Place". $file is the name of a file, such as profile.theme.toml.
pack-place = { $file }, line { $line }

# In the theme report when the common Dark palette also supplies the profile default.
pack-default-and-dark = Profile default and Dark
# In the theme report. $mode names the affected choice or choices. $token is the technical name of a colour, a size or a text style, such as safety.stop-fill or size.safety-min. Its value would hide a safety control or a safety state.
pack-mode-value-replaced = { $mode } — { $token } would hide a safety control or a safety state. Spurwerk uses the value of the base theme.
# Finding about a theme. $former is the technical name of a token that is out of use, $token its name now.
pack-renamed-token = { $former } is called { $token } now. It still works.
# In the theme report. $mode names the affected choice or choices. $foreground and $background are colour names. $ratio is the measured contrast and $minimum is the required contrast.
pack-mode-low-contrast = { $mode } — { $foreground } on { $background } has a contrast of { $ratio } to 1. It needs at least { $minimum } to 1.
# In the theme report when rounding hides a shortfall. $mode names the affected choice or choices. $foreground and $background are colour names. $minimum is the required contrast.
pack-mode-just-below-contrast = { $mode } — The contrast of { $foreground } on { $background } is just below { $minimum } to 1, the minimum required.
# Finding about a language. $family is the name of a font family, such as Noto Sans Georgian.
pack-no-font = This computer has no font called { $family }. Characters that Spurwerk's own fonts lack show as boxes.
# Finding about a language.
pack-right-to-left = This text runs from right to left. Spurwerk cannot show it in the right order yet.
# Finding about a language. $message is the ID of a message, $variable the name of a variable without the dollar sign.
pack-unknown-variable = The message { $message } uses { $variable }, which Spurwerk does not give it.
# Finding about a language. $message is the ID of a message, $variable the name of a variable without the dollar sign.
pack-missing-variable = The message { $message } leaves out { $variable }.
# Finding about a language. $message is the ID of a message. It refers to other messages or terms, which count each time.
pack-too-large-message = The message { $message } is too large together with the texts it refers to. Spurwerk shows it in another language.
# Finding about a language. $message is the ID of a message.
pack-obsolete-message = Spurwerk has no message { $message } any more.
# Finding about a language. $message is the ID of a message. The place is that in the English files.
pack-missing-message = The message { $message } is not translated and shows in English.
# The last row of a list of findings that is too long to show them all.
pack-more-findings = There are more findings than this list shows. Correct these first and check again.

# Title of the question before a theme or language is removed.
pack-remove-title = Remove it?
# Text of that question. $name is the name of a theme or of a language in itself.
pack-remove-text = { $name } is deleted from the data folder. If you use it now, Spurwerk goes back to its own.
# Button of that question.
pack-remove = Remove

# Brief message after a theme or language was installed.
pack-installed = Installed. You can choose it in the settings.
# Brief message after a theme or language was removed.
pack-removed = Removed
# Brief message after all themes and languages were read again.
packs-reloaded = Themes and languages read again
# Brief message after a template was written. $folder is the name of the new folder.
template-written = The template is in the folder { $folder }.

# Title of the dialog when a theme or language could not be read, installed or removed.
pack-failed-title = Nothing was changed
# Text of that dialog. $cause is a technical description in English.
pack-failed = Spurwerk could not do this: { $cause }

# Title of the dialog that asks for the place of the new folder.
theme-template-title = Save the theme template
# Suggested name of that folder; only letters that every platform allows in names.
theme-template-name = my-theme
# Title of the dialog that asks for the place of the new folder.
language-template-title = Save the language template
# Suggested name of that folder; only letters that every platform allows in names.
language-template-name = my-language
