# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.1 Creating a Dictionary

# Code 18.1.1
stock = {"pears": 5, "apples": 3, "plums": 2}
empty = {}
print(f"stock: {sorted(stock.items())}")
print(f"pears: {stock['pears']}, empty: {len(empty)}")

# Code 18.1.3
names = ["tea", "milk", "eggs"]
cents = [250, 120, 310]
prices = dict(zip(names, cents))
pairs = [("bread", 180), ("jam", 420)]
shelf = dict(pairs)
print(f"milk: {prices['milk']}, jam: {shelf['jam']}")
print(f"sizes: {len(prices)}, {len(shelf)}")

# Code 18.1.5
sales = {}
for fruit, count in [("pears", 2), ("plums", 1)]:
    sales[fruit] = count
print(f"sales: {sorted(sales.items())}")
