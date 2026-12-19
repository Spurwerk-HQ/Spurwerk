# job 5
# What the starts from Files left in the two folders.
set -u
root=$HOME/spike-files
for folder in exec download; do
    echo "== $folder"
    (cd "$root/$folder" && find . -printf '%M %p\n' | sort -k 2)
    if [ -f "$root/$folder/spurwerk-data/report.txt" ]; then
        cat "$root/$folder/spurwerk-data/report.txt"
    else
        echo "no report"
    fi
done
echo "== default data root"
ls -la "$HOME/.local/share/spurwerk" 2>&1
