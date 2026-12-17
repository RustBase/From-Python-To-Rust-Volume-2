# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 11.4 Adding Elements and Combining Lists

# Code 11.4.1
temps = [18.5, 21.0]
batch = [19.2, 17.8]

temps.append(20.1)
temps.extend(batch)
temps.insert(1, 19.9)

print(f"temps: {temps}")
print(f"batch: {batch}")

# Code 11.4.3
morning = [18.5, 21.0]
evening = [19.2, 17.8]
hourly = [[18.5, 18.9], [21.0], [19.2, 17.8]]

day = morning + evening
flat = [t for hour in hourly for t in hour]

print(f"day: {day}")
print(f"flat: {flat}")
