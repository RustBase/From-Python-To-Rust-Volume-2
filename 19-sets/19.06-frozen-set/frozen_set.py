# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.6 Immutable Sets

# Code 19.6.1
toppings = frozenset({"ham", "cheese", "veg"})
menu = {frozenset({"ham", "cheese"}): 9, frozenset({"veg"}): 7}
order = frozenset(["cheese", "ham"])
print(f"price: {menu[order]}")
print(f"toppings: {sorted(toppings)}")

# Code 19.6.3
combos = set()
for picked in [["ham", "cheese"], ["cheese", "ham"], ["veg"]]:
    combos.add(frozenset(picked))
print(f"distinct combos: {len(combos)}")
