# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.7 Stacks and Queues

# Code 19.7.1
def balanced(text):
    pairs = {")": "(", "]": "["}
    stack = []
    for ch in text:
        if ch in "([":
            stack.append(ch)
        elif ch in pairs:
            if not stack or stack.pop() != pairs[ch]:
                return False
    return not stack

for index, text in enumerate(["(a[b])", "(a]", "(("]):
    print(f"    text {index}: {text} -> {balanced(text)}")

# Code 19.7.3
from collections import deque

queue = deque([("report", 2), ("photo", 4)])
queue.append(("label", 3))
print(f"next: {queue[0]}")
while queue:
    name, pages = queue.popleft()
    print(f"    printing {name} ({pages} pages)")

# Code 19.7.5
from collections import deque

recent = deque(maxlen=3)
for job in [101, 103, 104, 105]:
    recent.append(job)
print(f"recent: {list(recent)}")
recent.appendleft(100)
recent.rotate(1)
print(f"rotated: {list(recent)}")
