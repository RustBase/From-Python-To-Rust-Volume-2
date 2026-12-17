# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.7 Modifying a List During Iteration

# Code 11.7.1
temps = [18.5, 21.0, 19.2]

for i in range(len(temps)):
    temps[i] = temps[i] + 0.5

print(f"calibrated: {temps}")

# Code 11.7.3
temps = [18.5, 21.0, 19.2, 22.4]

follow_ups = []
for t in temps:
    if t > 20.0:
        follow_ups.append(t - 1.0)
temps.extend(follow_ups)

print(f"with follow-ups: {temps}")
