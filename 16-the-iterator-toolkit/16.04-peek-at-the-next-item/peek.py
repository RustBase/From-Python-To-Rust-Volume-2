# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.4 Peeking at the Next Item

# Code 16.4.1
class Peekable:
    def __init__(self, items):
        self.items = iter(items)
        self.buffer = []

    def peek(self):
        if not self.buffer:
            self.buffer = [next(self.items, None)]
        return self.buffer[0]

    def next(self):
        value = self.peek()
        self.buffer = []
        return value

chars = Peekable("12+345-6")
tokens = []
while (c := chars.next()) is not None:
    token = c
    while c.isdigit() and (d := chars.peek()) is not None and d.isdigit():
        token += chars.next()
    tokens.append(token)
print(f"tokens: {tokens}")

# Code 16.4.3
from itertools import chain

readings = iter([7, 9, 4])
first = next(readings, None)
if first is not None:
    readings = chain([first], readings)
    print(f"starts with {first}")
print(f"all: {list(readings)}")
