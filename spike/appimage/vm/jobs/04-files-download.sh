# job 4
# Opens Files with the AppImage of mode 0644 in download/ selected, as a browser saves it.
set -u
nautilus --new-window --select "$HOME/spike-files/download/Spurwerk-0.0.1-spike-x86_64.AppImage" \
    > /dev/null 2>&1 &
sleep 3
echo "files opened"
