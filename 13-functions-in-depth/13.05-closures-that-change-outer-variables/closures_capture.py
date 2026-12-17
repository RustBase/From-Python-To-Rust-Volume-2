# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.5 Closures That Modify Outer Variables

# Code 13.5.1
def count_warm(readings):
    warm = 0
    def tick():
        nonlocal warm
        warm += 1
    for t in readings:
        if t > 20.0:
            tick()
    return warm

print(f"warm readings: {count_warm([18.5, 21.0, 23.5])}")

# Code 13.5.3
def for_each_warm(readings, action):
    for t in readings:
        if t > 20.0:
            action(t)

warm = []
for_each_warm([18.5, 21.0, 23.5], warm.append)
print(f"warm readings: {warm}")

# Code 13.5.5
uploads = 0

def record_upload():
    global uploads
    uploads += 1

record_upload()
record_upload()
print(f"uploads: {uploads}")
