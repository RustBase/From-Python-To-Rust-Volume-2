# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.9 Grouping Consecutive Items

# Code 16.9.1
from itertools import groupby

readings = ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"]
runs = [f"{status} x{len(list(run))}" for status, run in groupby(readings)]
print(f"runs: {runs}")

# Code 16.9.3
from itertools import groupby

readings = ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"]
for letter, run in groupby(readings, key=lambda s: s[0]):
    print(f"    letter {letter}: {len(list(run))}")

# Code 16.9.5
from itertools import groupby

readings = ["ok", "ok", "warn", "warn", "ok", "err", "err", "err", "ok"]
for status, run in groupby(sorted(readings)):
    print(f"    status {status}: {len(list(run))}")
