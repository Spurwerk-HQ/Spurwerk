# job 3
# Two folders for the start from Files, each with the continuous AppImage and the portable marker:
# exec/ with the AppImage executable, as after "Executable as Program", and download/ with mode
# 0644, as a browser saves it. Opens Files with the executable AppImage selected.
set -u
base=http://10.0.2.2:8765
name=Spurwerk-0.0.1-spike-x86_64.AppImage
root=$HOME/spike-files
rm -rf "$root"
mkdir -p "$root/exec" "$root/download"
for folder in exec download; do
    curl -sf -o "$root/$folder/$name" "$base/appimages/continuous/$name"
    : > "$root/$folder/spurwerk.portable"
done
chmod 0755 "$root/exec/$name"
chmod 0644 "$root/download/$name"
ls -l "$root/exec" "$root/download"
nautilus --new-window --select "$root/exec/$name" > /dev/null 2>&1 &
sleep 3
echo "files opened"
