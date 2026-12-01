set shell := ["bash", "-euo", "pipefail", "-c"]

current_year := `date +%Y`

new-day day year=current_year:
    #!/usr/bin/env bash
    set -euo pipefail
    day=$((10#{{day}}))
    padded=$(printf '%02d' "$day")
    source="{{year}}/src/bin/day$padded.rs"
    input="inputs/{{year}}/day$padded.txt"
    if [[ -e "$source" ]]; then
        echo "$source already exists" >&2
        exit 1
    fi
    if [[ ! -e "{{year}}/Cargo.toml" ]]; then
        mkdir -p "{{year}}"
        cat > "{{year}}/Cargo.toml" <<EOF
    [package]
    name = "aoc{{year}}"
    version = "0.1.0"
    edition.workspace = true

    [dependencies]
    common.workspace = true
    EOF
    fi
    mkdir -p "{{year}}/src/bin" "inputs/{{year}}"
    sed -e "s/__YEAR__/{{year}}/" -e "s/__DAY__/$day/" templates/day.rs > "$source"
    touch "$input"
    echo "created $source, paste your input into $input"

run day year=current_year:
    cargo run --release -p aoc{{year}} --bin day$(printf '%02d' "$((10#{{day}}))")

test day year=current_year:
    cargo test -p aoc{{year}} --bin day$(printf '%02d' "$((10#{{day}}))")
