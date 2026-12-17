# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.6 Looping While Popping

# Code 12.6.1
stack = [18.5, 21.0, 19.2]

while stack:
    t = stack.pop()
    print(f"    uploaded: {t}")

print(f"left: {stack}")

# Code 12.6.3
tasks = ["check", "report"]

while tasks:
    task = tasks.pop()
    print(f"    doing: {task}")
    if task == "report":
        tasks.append("send")
