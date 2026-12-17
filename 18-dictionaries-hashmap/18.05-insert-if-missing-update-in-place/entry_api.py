# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.5 Conditional Insertion and In Place Updates

# Code 18.5.1
settings = {"retries": 5}
retries = settings.setdefault("retries", 3)
timeout = settings.setdefault("timeout", 30)
print(f"retries: {retries}, timeout: {timeout}")
print(f"settings: {sorted(settings.items())}")

# Code 18.5.3
shipments = [("bolts", 40), ("nuts", 25), ("bolts", 10)]
stock, sizes = {}, {}
for item, qty in shipments:
    stock[item] = stock.get(item, 0) + qty
    sizes.setdefault(item, []).append(qty)
print(f"stock: {sorted(stock.items())}")
print(f"sizes: {sorted(sizes.items())}")

# Code 18.5.5
stock = {"bolts": 50, "nuts": 25}
orders = [("nuts", 25), ("washers", 5), ("bolts", 8)]
for index, (item, qty) in enumerate(orders):
    if item in stock:
        if qty >= stock[item]:
            del stock[item]
        else:
            stock[item] -= qty
    else:
        print(f"    order {index}: no {item} in stock")
print(f"stock: {sorted(stock.items())}")
