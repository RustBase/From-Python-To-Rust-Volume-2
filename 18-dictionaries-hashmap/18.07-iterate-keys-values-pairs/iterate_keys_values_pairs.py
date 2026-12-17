# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.7 Iterating over a Dictionary

# Code 18.7.1
stock = {"apples": 3, "pears": 0, "plums": 7}
for name, count in sorted(stock.items()):
    print(f"    {name}: {count}")
print(f"total: {sum(stock.values())}")
for name in stock:
    if stock[name] == 0:
        print(f"    reorder {name}")

# Code 18.7.3
prices = {"tea": 3, "milk": 2, "eggs": 5}
for name in prices:
    prices[name] += 1
    if name == "tea":
        prices[name] = 0
print(f"prices: {sorted(prices.items())}")

# Code 18.7.5
prices = {"tea": 3, "milk": 2, "eggs": 5}
print(f"items: {len(prices)}")
print(f"value: {sum(prices.values())}")
print(f"priciest: {max(prices.items(), key=lambda p: (p[1], p[0]))}")
