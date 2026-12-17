# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.3 Infinite Sequences

# Code 16.3.1
from itertools import count, cycle

tickets = ["login bug", "typo", "crash", "slow page", "refund"]
agents = ["John", "Mary"]
for number, ticket, agent in zip(count(1001), tickets, cycle(agents)):
    print(f"    #{number} {ticket} -> {agent}")

# Code 16.3.3
from itertools import count, islice

print(f"every 15: {list(islice(count(0, 15), 4))}")
print(f"down: {list(islice(count(10, -1), 3))}")
print(f"halves: {list(islice(count(0.0, 0.5), 4))}")

# Code 16.3.5
from itertools import repeat

print(f"line: {''.join(repeat('-', 3))}")
print(f"zeros: {list(repeat(0, 3))}")
