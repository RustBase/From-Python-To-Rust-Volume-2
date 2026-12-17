# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 19.2 Modifying and Querying a Set

# Code 19.2.1
online = {"john", "mary"}
online.add("lee")
online.remove("mary")
online.discard("zed")
online.update(["kim", "sara"])
print(f"online: {sorted(online)}")
print(f"lee in: {'lee' in online}, mary out: {'mary' not in online}")

# Code 19.2.3
online = {"john"}
for index, name in enumerate(["lee", "john"]):
    if name in online:
        print(f"    name {index}: {name} was already online")
    else:
        online.add(name)
        print(f"    name {index}: {name} joined")
removed = "zed" in online
online.discard("zed")
print(f"zed removed: {removed}")

# Code 19.2.5
blocked = {"spam_bot", "troll42"}
names = ["john", "troll42", "mary"]
allowed = [n for n in names if n not in blocked]
print(f"allowed: {allowed}")
open_rooms = {101, 204}
print(f"204 open: {204 in open_rooms}")
