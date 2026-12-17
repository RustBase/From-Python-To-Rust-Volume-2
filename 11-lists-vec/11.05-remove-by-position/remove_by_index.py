# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.5 Removing Elements by Position

# Code 11.5.1
log = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

last = log.pop()
second = log.pop(1)
del log[0]

print(f"last: {last}")
print(f"second: {second}")
print(f"log: {log}")

# Code 11.5.3
log = [18.5, 21.0, 19.2, 17.8, 20.1, 22.4, 23.0]

removed = log[1:3]
del log[1:3]
tail = log[3:]
del log[3:]

print(f"removed: {removed}")
print(f"tail: {tail}")
print(f"log: {log}")

# Code 11.5.5
log = [18.5, 21.0, 19.2, 17.8]
recent = [20.1, 22.4, 23.0]

del log[2:]
recent.clear()

print(f"log: {log}")
print(f"recent: {recent}")
