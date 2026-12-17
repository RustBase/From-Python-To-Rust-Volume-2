# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.8 Ordered Dictionaries

# Code 18.8.1
settings = {"host": "localhost", "port": "8080", "debug": "off",
            "name": "demo"}
settings["port"] = "9090"
del settings["debug"]
settings["debug"] = "on"
print(f"keys: {list(settings)}")
print(f"second: {list(settings.items())[1]}")

# Code 18.8.3
prices = {"pear": 4, "apple": 3, "mango": 9, "fig": 6}
for name in sorted(prices):
    print(f"    {name}: {prices[name]}")
early = [n for n in sorted(prices) if "a" <= n < "g"]
print(f"early: {early}")
print(f"first: {min(prices)}, last: {max(prices)}")

# Code 18.8.5
from collections import OrderedDict

cache = OrderedDict([("home", 1), ("docs", 1), ("blog", 1)])
cache["home"] += 1
cache.move_to_end("home")
oldest = cache.popitem(last=False)
print(f"evicted: {oldest}")
print(f"cache: {list(cache.items())}")
