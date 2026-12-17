# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.11 Choosing Between Panics and Results

# Code 14.11.1
def parse_hour(text):
    hour = int(text)
    if not 0 <= hour <= 23:
        raise ValueError(f"hour {hour} is not on the clock")
    return hour

def slot(hour):
    assert 0 <= hour <= 23, f"bug: slot({hour})"
    return hour * 4

for index, text in enumerate(["6", "25", "six"]):
    try:
        print(f"    text {index}: slot: {slot(parse_hour(text))}")
    except ValueError as e:
        print(f"    text {index}: bad input: {e}")
