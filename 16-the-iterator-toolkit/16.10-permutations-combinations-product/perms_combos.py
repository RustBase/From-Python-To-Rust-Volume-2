# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.10 Combinatoric Iterators

# Code 16.10.1
from itertools import combinations, permutations
from math import comb, perm

names = ["John", "Mary", "Lee", "Kim"]
podiums = ["-".join(p) for p in permutations(names[:3], 2)]
pairs = ["-".join(c) for c in combinations(names, 2)]
print(f"podiums: {podiums}")
print(f"pairs: {pairs}")
print(f"counts: {perm(4, 2)}, {comb(4, 2)}")

# Code 16.10.3
from itertools import combinations

names = ["John", "Mary", "Lee", "Kim"]
for a, b in combinations(names[:3], 2):
    print(f"    {a} works with {b}")

# Code 16.10.5
from itertools import product

sizes = ["S", "M"]
colors = ["red", "blue", "green"]
variants = [f"{s}-{c}" for s, c in product(sizes, colors)]
print(f"variants: {variants}")
bits = ["".join(map(str, b)) for b in product([0, 1], repeat=3)]
print(f"bits: {bits}")
