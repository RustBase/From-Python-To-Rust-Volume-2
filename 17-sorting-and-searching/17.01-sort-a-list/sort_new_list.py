# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.1 Sorting a List

# Code 17.1.1
scores = [72, 90, 85, 61]
ranked = sorted(scores)
print(f"ranked: {ranked}")
print(f"register: {scores}")
scores.sort()
print(f"sorted in place: {scores}")

# Code 17.1.3
scores = [72, 90, 85, 61]
passed = sorted(s for s in scores if s >= 70)
print(f"passed: {passed}")

# Code 17.1.5
scores = [72, 90, 85, 61]
scores.sort(reverse=True)
print(f"scores: {scores}")
players = [("John", 90), ("Mary", 72), ("Lee", 90)]
players.sort(key=lambda p: p[1], reverse=True)
print(f"players: {players}")
