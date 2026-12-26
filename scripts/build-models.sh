#!/usr/bin/env bash
# Rebuild the shipped Bevy model assets from editable Sculta scenes.
set -euo pipefail

cd "$(dirname "$0")/.."
command -v sculta >/dev/null || { echo 'Install the Sculta CLI to rebuild the models.' >&2; exit 1; }
[[ "${1:-}" == --gear || "${1:-}" == --creatures || "${1:-}" == --kits || "${1:-}" == --district || "${1:-}" == --scenery || "${1:-}" == --civilians ]] || command -v "${BONEDRY:-bonedry}" >/dev/null || {
    echo 'Set BONEDRY to the BoneDry executable, or put bonedry on your path.' >&2
    exit 1
}
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT

palette() {
    local prefix="$1" r g b
    read -r r g b <<< "$2"
    printf '%s_r=%s\n%s_g=%s\n%s_b=%s\n' "$prefix" "$r" "$prefix" "$g" "$prefix" "$b"
}

export_scene() {
    local name="$1"
    if ! sculta eval --scene --strict --out "$staging/$name.glb" "$staging/$name.sculta" >"$staging/$name.log" 2>&1; then
        cat "$staging/$name.log" >&2
        echo "Sculta export failed for $name." >&2
        exit 1
    fi
    printf 'Built %s\n' "$name"
}

scenery() {
    local name="$1" color="$2" settings="$3" source
    shift 3
    {
        printf 'units("m")\n'
        palette paint "$color"
        printf '%s\n' "$settings"
        cat art/sculta/scenery/common.sculta
        for source; do
            cat "art/sculta/scenery/$source.sculta"
        done
    } >"$staging/$name.sculta"
    export_scene "$name"
}

# Keep the denser cast profiles independent of other props.
profile() {
    printf 'profile_steps=%s\nbevel_steps=%s\n' "$1" "$2"
}

figure() {
    local name="$1" coat="$2" pants="$3" accent="$4" source
    local socket=''
    local combat=''
    local ranged=''
    local civilian=''
    shift 4
    {
        printf 'units("m")\n'
        profile 24 4
        palette coat "$coat"
        palette pants "$pants"
        palette accent "$accent"
        case "$name" in
            staff)
                palette complexion '0.51 0.31 0.22'
                palette hair '0.10 0.067 0.055'
                echo 'jaw=0.90'
                ;;
            press)
                palette complexion '0.76 0.54 0.40'
                palette hair '0.28 0.24 0.21'
                echo 'jaw=1.10'
                ;;
            *)
                palette complexion '0.69 0.47 0.34'
                palette hair '0.17 0.10 0.07'
                echo 'jaw=1.0'
                ;;
        esac
        for source; do
            cat "art/sculta/figures/$source.sculta"
        done
    } >"$staging/$name.sculta"
    export_scene "$name"
    if [[ "$name" == squad* ]]; then
        socket=--helmet-socket
        ranged=--ranged
    fi
    if [[ "$name" == squad* || "$name" == enemy* ]]; then
        combat=--combat
    fi
    case "$name" in
        public*|staff*) civilian=--civilian ;;
        press*) civilian=--press ;;
    esac
    # New faces, hair, clothes and props can go onto the shipped rig.
    if [[ -n "${refit:-}" && -n "$civilian" ]]; then
        python3 scripts/refit-figure.py "crates/game/assets/models/$name.glb" "$staging/$name.glb"
        return
    fi
    case "$name" in
        squad*|enemy*|public*|staff*|press*)
            if ! python3 scripts/rig-figure.py "$staging/$name.glb" "$staging/$name.glb" ${socket:+"$socket"} ${combat:+"$combat"} ${ranged:+"$ranged"} ${civilian:+"$civilian"} >"$staging/rig.log" 2>&1; then
                cat "$staging/rig.log" >&2
                echo "BoneDry export failed for $name." >&2
                exit 1
            fi
            ;;
    esac
}

gear() {
    local name="$1"
    {
        printf 'units("m")\n'
        if [[ "$name" == helmet-* ]]; then
            profile 32 4
        else
            profile 16 2
        fi
        cat art/sculta/figures/common.sculta
        if [[ -n "${2:-}" ]]; then
            palette kit "$2"
            cat art/sculta/gear/kit.sculta
        fi
        cat "art/sculta/gear/$name.sculta"
    } >"$staging/$name.sculta"
    export_scene "$name"
}

squad_kits() {
    local slate='0.25 0.37 0.46' style number
    for style in patrol recon ember iris; do
        gear "helmet-$style" "$slate"
        gear "pack-$style" "$slate"
    done
    gear pack-clinic "$slate"
    gear pack-relay "$slate"
    # The wearer's insignia stays on the uniform when equipment changes.
    for number in 01 02 03 04 05 06; do
        {
            printf 'units("m")\nserial="%s"\n' "$number"
            cat art/sculta/gear/number.sculta
        } >"$staging/number-$number.sculta"
        export_scene "number-$number"
    done
    python3 scripts/texture_figures.py "$staging"/{helmet,pack}-*.glb
}

squad() {
    figure squad '0.21 0.27 0.34' '0.19 0.25 0.31' '0.29 0.57 0.72' common body squad hands
}

public_coat='0.49 0.59 0.48'
public_pants='0.65 0.59 0.46'
window() {
    figure window "$public_coat" "$public_pants" '0.46 0.32 0.45' common body civilian jacket public hands window
    python3 scripts/texture_figures.py "$staging/window.glb"
}

commuter() {
    figure public "$public_coat" "$public_pants" '0.92 0.87 0.74' common body civilian jacket public hands
}

civilians() {
    commuter
    figure staff '0.26 0.49 0.43' '0.26 0.33 0.33' '0.92 0.87 0.74' common body civilian jacket staff hands
    figure press '0.28 0.43 0.55' '0.21 0.27 0.33' '0.92 0.87 0.74' common body civilian jacket press hands
}

creatures() {
    window
    figure silt "$gray" "$gray" '0.36 0.43 0.31' silt
    python3 scripts/texture_figures.py "$staging/silt.glb"
    python3 scripts/model_borer.py "$staging/borer.glb"
    python3 scripts/model_husk.py "$staging"
    python3 scripts/model_murmuration.py "$staging"

    local name
    for name in bulwark stoker vatborn; do
        cat art/sculta/creatures/{common,"$name"}.sculta >"$staging/$name.sculta"
        export_scene "$name"
    done
    python3 scripts/texture_creatures.py "$staging"/{bulwark,stoker,vatborn}.glb
}

mkdir -p crates/game/assets/models
# Rebuild the linked field studies together, including the civilian worn by a Window.
if [[ "${1:-}" == --cast ]]; then
    squad
    refit=1 commuter
    window
    python3 scripts/texture_figures.py "$staging"/{squad,public}.glb
    mv "$staging"/{squad.glb,squad-worn.png,public.glb,window.glb} crates/game/assets/models/
    exit 0
fi
gray='0.35 0.43 0.45'
if [[ "${1:-}" == --creatures ]]; then
    creatures
    mv "$staging"/*.{glb,png} crates/game/assets/models/
    exit 0
fi
if [[ "${1:-}" == --gear ]]; then
    gear carbine
    mv "$staging/carbine.glb" crates/game/assets/models/
    exit 0
fi
if [[ "${1:-}" == --kits ]]; then
    squad_kits
    mv "$staging"/*.glb crates/game/assets/models/
    exit 0
fi

# Rebuild civilian heads, clothes and props without BoneDry. The skeleton and
# clips are kept. A turned Window wears the same face and clothes.
# Use --civilian-rigs after pose or skeleton changes to rebake with BoneDry.
if [[ "${1:-}" == --civilians || "${1:-}" == --civilian-rigs ]]; then
    if [[ "$1" == --civilians ]]; then
        refit=1
    fi
    civilians
    python3 scripts/texture_figures.py "$staging"/{public,staff,press}.glb
    window
    mv "$staging"/*.glb crates/game/assets/models/
    exit 0
fi

teal='0.27 0.55 0.51'
blue='0.28 0.62 0.78'
amber='0.89 0.71 0.28'
orange='0.90 0.52 0.28'
scenery shop-tea '0.10 0.44 0.41' 'title="TEA"' planting shop tea
scenery shop-bakery '0.75 0.29 0.17' 'title="BAKE"' planting shop bakery
scenery shop-florist '0.29 0.46 0.29' 'title="BLOOM"' planting shop florist
scenery paving-poster "$gray" '' paving border planting poster
scenery paving-inlay "$gray" '' paving inlay
scenery paving-bins "$gray" '' paving border bins
scenery paving-litter "$gray" '' paving planting litter
scenery market-litter "$gray" '' wood-floor planting litter
if [[ "${1:-}" == --district ]]; then
    python3 scripts/texture_scenery.py "$staging"/*.glb
    mv "$staging"/*.{glb,png} crates/game/assets/models/
    exit 0
fi
scenery paving "$gray" '' paving
scenery paving-medallion "$gray" '' paving paving-medallion
scenery paving-drain "$gray" '' paving drain
scenery paving-border "$gray" '' paving border
scenery paving-bench "$gray" '' paving border bench
scenery paving-planter "$gray" '' paving border planting paving-planter
scenery station-floor "$gray" '' station-floor
scenery paving-exit "$gray" '' paving paving-exit
scenery deck "$gray" '' deck
scenery deck-stripe "$teal" '' deck deck-stripe
scenery deck-edge "$gray" '' deck deck-edge
scenery deck-pier "$gray" '' deck deck-edge planting deck-pier
scenery wood-floor "$gray" '' wood-floor
scenery wall '0.61 0.63 0.57' '' wall
scenery station-wall "$teal" '' station-wall
scenery station-sign "$teal" '' station-wall station-sign
scenery station-planter "$teal" '' planting station-planter
scenery glass-wall "$gray" 'glass_height=0.91' glass
scenery glass-prop "$gray" 'glass_height=0.48' glass
scenery crate "$gray" '' crate
scenery stall '0.91 0.32 0.18' '' planting stall
scenery pump "$teal" '' pump
scenery rubble "$gray" '' rubble
scenery water-main "$blue" '' utility water
scenery power-conduit "$orange" '' utility power
scenery gas-line "$amber" '' utility gas
scenery broken-water-main "$blue" $'pipe_radius=0.106\npipe_y=0.026' rubble broken-pipe
scenery broken-power-conduit "$orange" '' rubble broken-power
scenery broken-gas-line "$amber" $'pipe_radius=0.053\npipe_y=-0.075' rubble broken-pipe broken-gas-extra

python3 scripts/texture_scenery.py "$staging"/*.glb

if [[ "${1:-}" == --scenery ]]; then
    mv "$staging"/*.{glb,png} crates/game/assets/models/
    exit 0
fi

squad
figure enemy '0.38 0.18 0.19' '0.20 0.22 0.26' '0.66 0.30 0.29' common body enemy hands
civilians
squad_kits
gear carbine
creatures

# UVs use the exported bind-pose positions. Keep the maps inside each figure.
python3 scripts/texture_figures.py "$staging"/{squad,enemy,public,staff,press}.glb

mv "$staging"/*.{glb,png} crates/game/assets/models/
