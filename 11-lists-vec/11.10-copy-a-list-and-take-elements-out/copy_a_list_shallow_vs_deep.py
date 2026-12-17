# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.10 Copying a List and Moving Elements Out

# Code 11.10.1
import copy

rows = [[18.5, 21.0], [19.2, 17.8]]

shallow = rows.copy()
deep = copy.deepcopy(rows)
rows[0][0] = 99.9

print(f"shallow: {shallow}")
print(f"deep: {deep}")

# Code 11.10.3
names = ["Mary", "John", "Ann"]

first = names[0]
second = names[1]
names[1] = ""
last = names.pop()

print(f"first: {first}, second: {second}, last: {last}")
print(f"names: {names}")
