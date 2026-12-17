# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.11 Passing a List to a Function

# Code 11.11.1
def average(temps):
    return sum(temps) / len(temps)

def calibrate(temps, offset):
    for i in range(len(temps)):
        temps[i] += offset

def record(temps, reading):
    temps.append(reading)

log = [18.5, 21.0, 19.2]
calibrate(log, 0.5)
record(log, 20.1)

print(f"log: {log}")
print(f"average: {average(log):.1f}")

# Code 11.11.3
def archive(temps):
    stored = list(temps)
    return len(stored)

log = [19.0, 21.5, 19.7, 20.1]
count = archive(log)

print(f"archived: {count}")
