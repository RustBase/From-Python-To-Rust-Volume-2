# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 13.2 Default and Keyword Arguments

# Code 13.2.1
def connect(host, port=5432, retries=3):
    return f"{host}:{port} (retries {retries})"

print("defaults:", connect("north"))
print("port given:", connect("north", 6543))
print("retries given:", connect("north", retries=5))

# Code 13.2.3
def fmt(t, unit="C", digits=1):
    return f"{t:.{digits}f} {unit}"

print("default unit:", fmt(21.0))
print("unit given:", fmt(69.8, unit="F"))
