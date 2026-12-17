# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 18.2 Looking Up a Key

# Code 18.2.1
ports = {"http": 80, "https": 443}
print(f"http port: {ports['http']}")
for index, service in enumerate(["https", "ftp"]):
    port = ports.get(service)
    if port is None:
        print(f"    service {index}: {service} -> not configured")
    else:
        print(f"    service {index}: {service} -> {port}")

# Code 18.2.3
settings = {"theme": "dark", "lang": "en"}
for index, name in enumerate(["theme", "font"]):
    print(f"    setting {index}: {name} set: {name in settings}")
if "theme" in settings:
    print(f"theme is {settings['theme']}")

# Code 18.2.5
discounts = {"gold": 20, "silver": 10}
for index, tier in enumerate(["gold", "bronze"]):
    print(f"    tier {index}: {tier} -> {discounts.get(tier, 0)}")
nicknames = {"john": "Johnny"}
for index, person in enumerate(["john", "mary"]):
    print(f"    person {index}: hello, {nicknames.get(person, person)}")
