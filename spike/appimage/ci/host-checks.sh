#!/bin/sh
# Host cases of the AppImage spike for one AppImage. Each case runs with a clean environment, its
# own HOME and TMPDIR and the working folder elsewhere/, and writes the command, the program's
# report, the exit status and the files left behind to <output folder>/<case>.txt.
# Usage: host-checks.sh <AppImage> <plain program> <output folder>
set -u

appimage=$(readlink -f "$1")
plain=$(readlink -f "$2")
mkdir -p "$3"
out=$(readlink -f "$3")
name=$(basename "$appimage")
renamed=$(printf '%s' "$name" | sed 's/-0\.0\.1-/-0.0.2-/')
base=$(mktemp -d)
std_path=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
empty_path=$base/empty-path
mkdir "$empty_path"

# Creates <base>/<folder> with app/<AppImage>, home, tmp and elsewhere and prints its path.
prepare() {
    prepared=$base/$1
    mkdir -p "$prepared/app" "$prepared/home" "$prepared/tmp" "$prepared/elsewhere"
    cp "$appimage" "$prepared/app/$name"
    printf '%s' "$prepared"
}

# Runs one case: run <case> <folder> [VARIABLE=value ...] <command> [arguments ...]
run() {
    case_name=$1
    case_dir=$2
    shift 2
    {
        echo "\$ $*"
        (cd "$case_dir/elsewhere" && env -i HOME="$case_dir/home" TMPDIR="$case_dir/tmp" \
            PATH="$std_path" "$@")
        echo "exit=$?"
        echo "--- files after exit"
        (cd "$case_dir" && find . -mindepth 1 -printf '%M %p\n' | sort -k 2)
    } > "$out/$case_name.txt" 2>&1
}

dir=$(prepare default)
run 01-mounted-default "$dir" "$dir/app/$name"

dir=$(prepare portable)
: > "$dir/app/spurwerk.portable"
run 02-mounted-portable "$dir" "$dir/app/$name"
mkdir "$dir/bin"
ln -s "$dir/app/$name" "$dir/bin/spurwerk"
run 03-mounted-portable-symlink "$dir" "$dir/bin/spurwerk"
cp "$dir/app/$name" "$dir/app/$renamed"
run 04-mounted-portable-renamed "$dir" "$dir/app/$renamed"
run 05-mounted-portable-option "$dir" "$dir/app/$name" --data-root "$dir/option-root"
run 06-mounted-portable-variable "$dir" SPWK_DATA_ROOT="$dir/variable-root" "$dir/app/$name"
run 07-extracted-flag-portable "$dir" "$dir/app/$name" --appimage-extract-and-run
run 08-extracted-variable-portable "$dir" APPIMAGE_EXTRACT_AND_RUN=1 "$dir/app/$name"
run 09-no-fusermount "$dir" PATH="$empty_path" "$dir/app/$name"
run 10-no-fusermount-extracted "$dir" PATH="$empty_path" "$dir/app/$name" \
    --appimage-extract-and-run

dir=$(prepare dot-home)
mkdir "$dir/app/$name.home"
run 11-dot-home "$dir" "$dir/app/$name"
: > "$dir/app/spurwerk.portable"
run 12-dot-home-and-marker "$dir" "$dir/app/$name"

dir=$(prepare dot-config)
mkdir "$dir/app/$name.config"
run 13-dot-config "$dir" "$dir/app/$name"

dir=$(prepare inherited-variable)
: > "$dir/app/spurwerk.portable"
mkdir "$dir/plain"
cp "$plain" "$dir/plain/"
run 14-plain-with-inherited-variables "$dir" APPIMAGE="$dir/app/$name" APPDIR="$dir/tmp" \
    "$dir/plain/$(basename "$plain")"

dir=$(prepare read-only)
: > "$dir/app/spurwerk.portable"
chmod a-w "$dir/app"
run 15-read-only-folder "$dir" "$dir/app/$name"
chmod u+w "$dir/app"

rm -rf "$base"
