# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.1 Creating a Set

# Code 19.1.1
tags = {"rust", "python", "web", "rust"}
same = set(["web", "rust", "python", "web"])
empty = set()
print(f"tags: {sorted(tags)}")
print(f"equal: {tags == same}, empty: {len(empty)}")

# Code 19.1.3
raw = ["Rust", "python ", "RUST", "Go", " python"]
unique = {t.strip().lower() for t in raw}
short = {t for t in unique if len(t) < 5}
print(f"unique: {sorted(unique)}")
print(f"short: {sorted(short)}")
