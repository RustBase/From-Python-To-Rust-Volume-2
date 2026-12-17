# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 15.10 Descriptive Statistics

# Code 15.10.1
import statistics

temps = [18.5, 21.0, 19.5, 22.0, 20.0]
print(f"mean: {statistics.mean(temps)}")
print(f"median: {statistics.median(temps)}")
print(f"median of four: {statistics.median(temps[:4])}")

# Code 15.10.3
import statistics

temps = [18.5, 21.0, 19.5, 22.0, 20.0]
print(f"stdev: {statistics.stdev(temps):.2f}")
