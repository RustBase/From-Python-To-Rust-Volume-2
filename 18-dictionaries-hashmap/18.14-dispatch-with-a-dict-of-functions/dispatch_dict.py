# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.14 Dispatch Tables

# Code 18.14.1
def add(a, b): return a + b
def sub(a, b): return a - b
def mul(a, b): return a * b

ops = {"add": add, "sub": sub, "mul": mul}
commands = [("add", 6, 3), ("mul", 6, 3), ("pow", 2, 3)]
for index, (name, a, b) in enumerate(commands):
    op = ops.get(name)
    if op is None:
        print(f"    command {index}: {name} -> unknown command")
    else:
        print(f"    command {index}: {name} -> {op(a, b)}")

# Code 18.14.3
def apply(name, a, b):
    match name:
        case "add": return a + b
        case "sub": return a - b
        case "mul": return a * b
        case _: return None

for index, name in enumerate(["sub", "pow"]):
    print(f"    command {index}: {name} -> {apply(name, 6, 3)}")

# Code 18.14.5
steps = [lambda x: x * 2, lambda x: x + 5, abs]
value = -4
for index, step in enumerate(steps):
    value = step(value)
    print(f"    step {index}: value {value}")
