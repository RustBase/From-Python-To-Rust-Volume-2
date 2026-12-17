# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.6 Removing Elements by Value or Condition

# Code 11.6.1
codes = ['N', 'S', 'E', 'W', 'S']

codes.remove('S')

print(f"codes: {codes}")

# Code 11.6.3
temps = [18.5, -99.0, 21.0, -99.0, 19.2]

temps = [t for t in temps if t != -99.0]

print(f"valid: {temps}")

# Code 11.6.5
winds = ['N', 'N', 'S', 'E', 'E', 'N']

changes = [w for i, w in enumerate(winds) if i == 0 or w != winds[i - 1]]
directions = sorted(set(winds))

print(f"changes: {changes}")
print(f"directions: {directions}")
