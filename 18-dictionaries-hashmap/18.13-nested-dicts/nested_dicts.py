# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.13 Nested Dictionaries

# Code 18.13.1
rosters = {"math": ["John", "Mary"], "art": ["Lee"]}
rosters["math"].append("Kim")
rosters.setdefault("music", []).append("Sara")
print(f"math: {', '.join(rosters['math'])}")
print(f"classes: {sorted(rosters)}")

# Code 18.13.3
grades = {"John": {"math": 90, "art": 75}, "Mary": {"math": 60}}
grades["Mary"]["art"] = 82
grades.setdefault("Lee", {})["art"] = 70
print(f"John math: {grades['John']['math']}")
print(f"Mary art: {grades['Mary']['art']}")
print(f"Lee math: {grades.get('Lee', {}).get('math')}")
