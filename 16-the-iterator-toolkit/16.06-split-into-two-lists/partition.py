# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.6 Partitioning into Two Lists

# Code 16.6.1
scores = [72, 45, 90, 38, 66]
passed = [s for s in scores if s >= 50]
failed = [s for s in scores if s < 50]
print(f"passed: {passed}")
print(f"failed: {failed}")

# Code 16.6.3
pairs = [("John", 72), ("Mary", 85), ("Lee", 90)]
names, scores = zip(*pairs)
print(f"names: {list(names)}")
print(f"scores: {list(scores)}")
print(f"pairs kept: {len(pairs)}")

# Code 16.6.5
rows = [("John", 72, "B"), ("Mary", 85, "A")]
who, marks, grades = zip(*rows)
print(f"who: {list(who)}")
print(f"marks: {list(marks)}")
print(f"grades: {list(grades)}")
