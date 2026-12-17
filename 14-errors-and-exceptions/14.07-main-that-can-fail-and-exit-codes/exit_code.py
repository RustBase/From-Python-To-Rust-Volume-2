# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.7 Fallible Main Functions and Exit Codes

# Code 14.7.3
def main():
    t = float("21.5")
    print(f"reading: {t}")

main()

# Code 14.7.1
import sys

def run(text):
    t = float(text)
    print(f"reading: {t}")

try:
    run("n/a")
except ValueError as e:
    print(f"error: {e}", file=sys.stderr)
    sys.exit(2)
