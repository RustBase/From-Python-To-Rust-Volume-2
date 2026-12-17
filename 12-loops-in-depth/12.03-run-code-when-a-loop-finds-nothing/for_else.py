# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.3 Handling a Loop That Finds Nothing

# Code 12.3.1
days = [[18.5, 21.0], [17.8, 19.2]]

for index, temps in enumerate(days):
    for t in temps:
        if t > 20.0:
            print(f"    day {index}: first warm: {t}")
            break
    else:
        print(f"    day {index}: no warm reading")

# Code 12.3.3
temps = [17.8, 19.2]

found = False
for t in temps:
    if t > 20.0:
        found = True
        break

print(f"warm reading: {found}")
