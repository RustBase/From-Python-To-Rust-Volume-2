# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.11 Iterator Performance

# Code 16.11.1
readings = [3, 4, 5, 6]
chain_total = sum(r * r for r in readings if r % 2 == 0)
loop_total = 0
for r in readings:
    if r % 2 == 0:
        loop_total += r * r
print(f"chain: {chain_total}, loop: {loop_total}")

# Code 16.11.3
readings = [3, 4, 5, 6]
gen = (r * r for r in readings if r % 2 == 0)
print(f"type: {type(gen).__name__}")
print(f"has a frame: {gen.gi_frame is not None}")
