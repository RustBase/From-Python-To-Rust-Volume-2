# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.12 Valid Key Types

# Code 18.12.1
seats = {(1, 1): "John", (1, 2): "Mary", (2, 1): "Lee"}
print(f"seat (1, 2): {seats[(1, 2)]}")
print(f"seat (9, 9): {seats.get((9, 9), 'empty')}")
print(f"chart: {sorted(seats.items())}")

# Code 18.12.3
prices = [19.99, 5.5, 19.99, 7.25]
sales = {}
for price in prices:
    sales[price] = sales.get(price, 0) + 1
print(f"sold at 19.99: {sales[19.99]}")
print(f"0.1 + 0.2 == 0.3: {0.1 + 0.2 == 0.3}")

# Code 18.12.5
sales = {}
for price in [19.99, 5.5, 19.99]:
    sales[price] = sales.get(price, 0) + 1
keys = sorted(sales)
print(f"keys: {keys}, sold at 19.99: {sales[19.99]}")
