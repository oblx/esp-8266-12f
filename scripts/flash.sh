#!/usr/bin/env bash
# Build + flash one example.
#   scripts/flash.sh              # default: sta_http
#   scripts/flash.sh blinky
#   scripts/flash.sh sta_gpio
#   scripts/flash.sh sta_http
set -euo pipefail
cd "$(dirname "$0")/.."

if [ -f "$HOME/export-esp.sh" ]; then
	# shellcheck disable=SC1090
	source "$HOME/export-esp.sh"
fi
if [ -f .env ]; then set -a; # shellcheck disable=SC1091
	source .env; set +a; fi
export PATH="${HOME}/esp/xtensa-lx106-elf/bin:${HOME}/.local/bin:${PATH:-}"

TARGET="${1:-sta_http}"
PORT="${ESP12F_PORT:-/dev/ttyUSB0}"
BAUD="${ESP12F_FLASH_BAUD:-115200}"
FLASH_SIZE="4MB-c1" # map 6 — must match SPI_FLASH_SIZE_MAP

ESPTOOL="${ESPTOOL:-$(command -v esptool || true)}"
if [ -z "$ESPTOOL" ]; then
	echo "esptool not found in PATH" >&2
	exit 1
fi

# Serial nodes often need root on stock udev; override with ESP12F_ESPTOOL_PREFIX=""
# when the user is in the dialout group.
ESPTOOL_PREFIX="${ESP12F_ESPTOOL_PREFIX-sudo -E}"

case "$TARGET" in
	blinky|sta_gpio|sta_http)
		cargo +esp build --release --example "$TARGET" -Zbuild-std=core,compiler_builtins
		ELF="target/xtensa-esp8266-none-elf/release/examples/${TARGET}"
		;;
	*)
		echo "unknown target: $TARGET (blinky|sta_gpio|sta_http)" >&2
		exit 2
		;;
esac

"$ESPTOOL" --chip esp8266 elf2image --flash-size "$FLASH_SIZE" "$ELF" -o target/

python3 - <<'PY'
from pathlib import Path
d = Path("target/0x00000.bin").read_bytes()
m = (d[3] >> 4) & 0xF
print(f"header map={m} (want 6)")
if m != 6:
	raise SystemExit("image header is not 4MB-c1 / map 6")
PY

# shellcheck disable=SC2086
$ESPTOOL_PREFIX env PYTHONPATH="${PYTHONPATH:-}" "$ESPTOOL" \
	--port "$PORT" --baud "$BAUD" write-flash --flash-size "$FLASH_SIZE" \
	0x00000 target/0x00000.bin \
	0x08000 target/0x08000.bin \
	0x3FB000 vendor/sdk-bin/blank.bin \
	0x3FC000 vendor/sdk-bin/esp_init_data_default_v08.bin

echo "flashed ${TARGET} → ${PORT}"
