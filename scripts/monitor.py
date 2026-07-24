#!/usr/bin/env python3
"""Dual-baud serial sniff: ROM @74880 then app @115200."""
from __future__ import annotations

import argparse
import sys
import time

try:
	import serial
except ImportError:
	sys.stderr.write("need pyserial: pip install pyserial\n")
	sys.exit(1)


def reset(s: serial.Serial) -> None:
	s.dtr = False
	s.rts = True
	time.sleep(0.1)
	s.dtr = True
	s.rts = False
	time.sleep(0.1)
	s.rts = True
	time.sleep(0.1)
	s.dtr = False
	s.rts = False


def dump(port: str, baud: int, seconds: float, label: str) -> None:
	s = serial.Serial(port, baud, timeout=0.2)
	if label == "74880":
		reset(s)
	sys.stdout.write(f"--- {baud} ---\n")
	sys.stdout.flush()
	end = time.time() + seconds
	while time.time() < end:
		data = s.read(256)
		if data:
			sys.stdout.buffer.write(data)
			sys.stdout.buffer.flush()
	s.close()


def main() -> None:
	p = argparse.ArgumentParser(description=__doc__)
	p.add_argument("-p", "--port", default="/dev/ttyUSB0")
	p.add_argument("--rom-s", type=float, default=8.0, help="seconds at 74880")
	p.add_argument("--app-s", type=float, default=20.0, help="seconds at 115200")
	args = p.parse_args()
	dump(args.port, 74880, args.rom_s, "74880")
	time.sleep(0.3)
	dump(args.port, 115200, args.app_s, "115200")


if __name__ == "__main__":
	main()
