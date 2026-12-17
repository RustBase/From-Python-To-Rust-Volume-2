# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.4 Passing a Function as an Argument

# Code 13.4.1
def to_fahrenheit(c):
    return c * 9 / 5 + 32

def convert_all(readings, f):
    result = []
    for r in readings:
        result.append(f(r))
    return result

readings = [18.5, 21.0]
offset = 0.5
print(f"fahrenheit: {convert_all(readings, to_fahrenheit)}")
print(f"calibrated: {convert_all(readings, lambda r: r + offset)}")

# Code 13.4.3
def to_fahrenheit(c):
    return c * 9 / 5 + 32

def to_kelvin(c):
    return c + 273.15

units = [("F", to_fahrenheit), ("K", to_kelvin)]
for index, (name, f) in enumerate(units):
    print(f"    unit {index}: 21.0 C in {name}: {f(21.0):.2f}")
