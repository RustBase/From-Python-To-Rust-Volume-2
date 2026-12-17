# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.3 Removing Duplicates While Preserving Order

# Code 19.3.1
signups = ["john@x.io", "mary@x.io", "JOHN@x.io", "john@x.io", "lee@x.io"]
unique = list(dict.fromkeys(signups))
print(f"unique: {unique}")

# Code 19.3.3
signups = ["john@x.io", "mary@x.io", "JOHN@x.io", "john@x.io", "lee@x.io"]
seen = set()
by_person = []
for email in signups:
    key = email.lower()
    if key not in seen:
        seen.add(key)
        by_person.append(email)
print(f"by person: {by_person}")
