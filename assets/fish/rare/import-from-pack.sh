#!/usr/bin/env bash
set -euo pipefail

ZIP_PATH="${1:-2D_fish_sprites_pack.zip}"
DEST="assets/fish/rare/sprites"
mkdir -p "$DEST"

if [[ ! -f "$ZIP_PATH" ]]; then
  echo "ZIP not found: $ZIP_PATH" >&2
  echo "Pass the supplied 2D_fish_sprites_pack.zip path as the first argument." >&2
  exit 1
fi

codes=(
  clownfish blue_tang lionfish koi anglerfish pufferfish_inflated
  fancy_goldfish betta largemouth_bass bluefin_tuna rainbow_trout
  sockeye_salmon swordfish hammerhead_shark great_white_shark manta_ray
  channel_catfish piranha moray_eel seahorse ocean_sunfish flounder
  freshwater_angelfish mandarinfish silver_arowana
)

for code in "${codes[@]}"; do
  entry="sprite/48px_studio/${code}_nopalette.png"
  unzip -p "$ZIP_PATH" "$entry" > "$DEST/${code}.png"
  test -s "$DEST/${code}.png"
  echo "Imported $code"
done

echo "Imported ${#codes[@]} Rare fish sprite sheets into $DEST"
