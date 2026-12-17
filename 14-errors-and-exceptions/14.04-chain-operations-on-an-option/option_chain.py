# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.4 Chaining Operations on Optional Values

# Code 14.4.1
def latest(temps):
    return temps[-1] if temps else None

for index, temps in enumerate([[18.5, 21.0], []]):
    t = latest(temps)
    f = t * 9 / 5 + 32 if t is not None else None
    print(f"    day {index}: fahrenheit: {f}")

# Code 14.4.3
def plausible(text):
    try:
        t = float(text)
    except ValueError:
        return None
    return t if -90.0 <= t <= 60.0 else None

for index, text in enumerate(["21.5", "75.0", "n/a"]):
    print(f"    text {index}: {text} -> {plausible(text)}")

# Code 14.4.5
names = ["north", "south"]
readings = [21.5]

def reading_for(name):
    if name not in names:
        return None
    i = names.index(name)
    return readings[i] if i < len(readings) else None

for index, name in enumerate(["north", "south", "east"]):
    print(f"    name {index}: {name} -> {reading_for(name)}")
