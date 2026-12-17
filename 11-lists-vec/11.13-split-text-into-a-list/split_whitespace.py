# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.13 Splitting Text into a List

# Code 11.13.1
line = "  18.5  21.0 19.2 "
record = "N,S,,E"

readings = line.split()
codes = record.split(",")

print(f"readings: {readings}")
print(f"codes: {codes}")

# Code 11.13.3
setting = "path=/data=archive"

first_cut = setting.split("=", 1)
last_cut = setting.rsplit("=", 1)

print(f"first cut: {first_cut}")
print(f"last cut: {last_cut}")

# Code 11.13.5
report = "18.5\n21.0\r\n19.2\n"

rows = report.splitlines()

print(f"rows: {rows}")
