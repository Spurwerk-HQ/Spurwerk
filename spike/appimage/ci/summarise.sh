#!/bin/sh
# Prints one Markdown table row per case file under <results folder>: exit status, launch kind,
# data-root source and path, starts, APPDIR mode and write probe; for a case whose program never
# ran, the first line of its output instead of the launch kind.
# Usage: summarise.sh <results folder>
set -u

results=$1

value() {
    sed -n "s/^$1=//p" "$2" | head -n 1
}

echo "| Case | Exit | Launch | Source | Data root | Starts | APPDIR mode | APPDIR write |"
echo "|---|---|---|---|---|---|---|---|"
find "$results" \( -path '*/host/*' -o -path '*/container/*' \) -name '*.txt' ! -name '00-*' |
    sort |
    while read -r file; do
        launch=$(value launch "$file")
        if [ -z "$launch" ]; then
            launch="not started: $(sed -n '2p' "$file" | cut -c 1-100)"
        fi
        root=$(value data_root "$file" | sed 's#^/tmp/tmp\.[^/]*/##')
        printf '| %s | %s | %s | %s | %s | %s | %s | %s |\n' \
            "${file#"$results"/}" "$(value exit "$file")" "$launch" \
            "$(value data_root_source "$file")" "$root" "$(value starts "$file")" \
            "$(value appdir_mode "$file")" "$(value appdir_write "$file")"
    done
