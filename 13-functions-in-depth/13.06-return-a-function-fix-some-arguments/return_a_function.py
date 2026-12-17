# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.6 Returning Functions and Partial Application

# Code 13.6.1
def make_converter(offset):
    def convert(t):
        return t + offset
    return convert

north = make_converter(0.5)
south = make_converter(-0.3)
print(f"north: {north(21.0)}")
print(f"south: {south(21.0)}")

# Code 13.6.3
from functools import partial

def scale(t, factor, offset):
    return t * factor + offset

to_fahrenheit = partial(scale, factor=1.8, offset=32.0)
print(f"fahrenheit: {to_fahrenheit(21.0):.1f}")
