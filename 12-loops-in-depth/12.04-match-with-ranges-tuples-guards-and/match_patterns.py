# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.4 Advanced Match Patterns

# Code 12.4.1
def describe(t):
    match t:
        case 0:
            return "freezing point"
        case t if t < 0:
            return "below freezing"
        case t if t <= 25:
            return f"mild ({t})"
        case _:
            return "hot"

for index, t in enumerate([0, -3, 18, 31]):
    print(f"    reading {index}: {t} -> {describe(t)}")

# Code 12.4.3
for index, reading in enumerate([(21, "C"), (70, "F"), (5, "K")]):
    match reading:
        case (t, "C") if t > 20:
            print(f"    reading {index}: warm: {t} C")
        case (t, ("C" | "F") as unit):
            print(f"    reading {index}: ok: {t} {unit}")
        case (_, unit):
            print(f"    reading {index}: unsupported unit: {unit}")
