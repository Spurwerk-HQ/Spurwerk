## Protocol monitor: the panel with the messages between Spurwerk and the command stations

# In the panel while no command station is connected.
monitor-no-station = No command station is connected.
# Button that stays pressed while messages are recorded.
monitor-record = Record
# Button that saves the recorded messages into a file. The dots say that a dialog follows.
monitor-save = Save…
# Button that forgets the recorded messages.
monitor-clear = Clear
# Name of the field above the table that filters it, also shown in the field while it is empty.
monitor-search = Filter messages
# Name of the button in that field that empties it.
monitor-search-clear = Clear filter
# Below the field. $shown is the number of rows in the table, $count the number without the filter.
monitor-results = { $shown } of { $count } shown
# In place of the table while messages are recorded and none has come yet.
monitor-waiting = No messages yet. Spurwerk records them while this panel is in view.
# In place of the table while nothing is recorded.
monitor-paused = Recording is off.
# In place of the table when nothing matches the filter.
monitor-no-match = Nothing matches the filter.
# Title of the column with the seconds since the start of the program. Keep it short.
monitor-time = Time (s)
# A time in that column. $seconds has three decimals.
monitor-seconds = { $seconds }
# Title of the column with the name that the user gave the connection.
monitor-connection = Connection
# Title of the column that says which way a message went. Keep it short.
monitor-direction = Direction
# Title of the column with the messages themselves.
monitor-message = Message
# In the column "Direction": from Spurwerk to the command station.
monitor-sent = Sent
# In the column "Direction": from the command station to Spurwerk.
monitor-received = Received
# In the column "Message": here messages are missing, because they came faster than the panel takes them. $count says how many.
monitor-missed = { $count ->
    [one] { $count } message is missing: it came too fast.
   *[other] { $count } messages are missing: they came too fast.
}
# What assistive technology says of the row that the user chose.
monitor-selected = Selected
# Title of the dialogs that lead to the file.
monitor-save-title = Save messages
# Text of the first of these dialogs. $count is the number of recorded messages and gaps.
monitor-save-content = { $count ->
    [one] The file will hold the one recorded entry
   *[other] The file will hold all { $count } recorded entries, also those that the filter hides
}, with the time, the name of the connection, the direction and the message. It will hold no passwords and no keys.
# Button of that dialog that goes on to the choice of the file.
monitor-save-choose = Choose file…
# The name that is offered for the file, without its ending.
monitor-file-name = Spurwerk messages
# The kind of file in the dialog that chooses it.
monitor-file-kind = CSV tables
# Shown for a moment once the file is written. $file is its name without its folder.
monitor-saved = Messages saved in { $file }.
# Told in a dialog when the file was not written. $file is its name without its folder.
monitor-save-no-folder = The messages were not saved: the folder for { $file } does not exist. Choose another folder.
# The same: the user may not write there.
monitor-save-denied = The messages were not saved: { $file } or its folder is protected. Choose another folder or another name.
# The same: the disk is full.
monitor-save-no-space = The messages were not saved: there is no space left for { $file }. Free some space or choose another drive.
# The same, for any other reason.
monitor-save-not-written = The messages were not saved: { $file } cannot be written. Choose another folder.
