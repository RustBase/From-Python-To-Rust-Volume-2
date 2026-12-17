# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.5 Running Totals

# Code 16.5.1
from itertools import accumulate

changes = [100, -30, 50, -90, 20]
balances = list(accumulate(changes))
print(f"balances: {balances}")

# Code 16.5.3
from itertools import accumulate

balances = [100, 70, 120, 30, 50]
print(f"lowest: {list(accumulate(balances, min))}")
changes = [100, -30, 50, -90, 20]
print(f"with start: {list(accumulate(changes, initial=0))}")

# Code 16.5.5
from itertools import accumulate, takewhile

changes = [100, -30, 50, -90, 20]
alert = list(takewhile(lambda b: b >= 50, accumulate(changes)))
print(f"until below 50: {alert}")
