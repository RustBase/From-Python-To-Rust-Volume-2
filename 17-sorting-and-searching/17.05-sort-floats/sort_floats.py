# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.5 Sorting Floats

# Code 17.5.1
import math

readings = [21.5, math.nan, 19.75, 22.0]
in_order = sorted(readings, key=lambda r: (math.isnan(r), r))
print(f"in order: {in_order}")

# Code 17.5.3
import math

readings = [21.5, math.nan, 19.75, 22.0]
valid = sorted(r for r in readings if not math.isnan(r))
print(f"valid: {valid}")
rooms = [("hall", 18.5), ("kitchen", 22.0), ("study", 20.25)]
rooms.sort(key=lambda r: r[1], reverse=True)
print(f"warmest first: {rooms}")
