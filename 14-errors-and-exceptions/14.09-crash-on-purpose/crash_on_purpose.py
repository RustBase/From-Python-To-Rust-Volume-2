# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 14.9 Deliberate Panics

# Code 14.9.3
interval = int("15")
print(f"every {interval} minutes")

# Code 14.9.5
def export_csv():
    raise NotImplementedError("CSV export")

ready = False
if ready:
    export_csv()
print("export not ready yet")

# Code 14.9.1
interval = int("15m")
print(f"every {interval} minutes")
