# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.3 Sorting by Multiple Keys

# Code 17.3.1
staff = [("John", "sales", 52), ("Mary", "ops", 61), ("Lee", "sales", 47),
         ("Kim", "ops", 70), ("Sara", "sales", 52)]
staff.sort(key=lambda p: (p[1], p[2]))
print(f"pay up: {[p[0] for p in staff]}")
staff.sort(key=lambda p: (p[1], -p[2]))
print(f"pay down: {[p[0] for p in staff]}")

# Code 17.3.3
staff = [("John", "sales", 52), ("Mary", "ops", 61), ("Lee", "sales", 47),
         ("Kim", "ops", 70), ("Sara", "sales", 52)]
staff.sort(key=lambda p: p[0], reverse=True)
staff.sort(key=lambda p: p[1])
print(f"names down: {[p[0] for p in staff]}")
