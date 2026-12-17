# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.2 Sorting by a Key

# Code 17.2.1
files = [("notes.txt", 12), ("photo.png", 340), ("data.csv", 57)]
files.sort(key=lambda f: f[1])
print(f"by size: {[f[0] for f in files]}")
files.sort(key=lambda f: f[0])
print(f"by name: {[f[0] for f in files]}")

# Code 17.2.3
files = ["notes.txt", "photo.png", "data.csv"]
files.sort(key=lambda f: f.rsplit(".")[-1])
print(f"by type: {files}")

# Code 17.2.5
names = ["bob", "Alice", "carol", "Dave"]
print(f"plain: {sorted(names)}")
print(f"ignoring case: {sorted(names, key=str.lower)}")
