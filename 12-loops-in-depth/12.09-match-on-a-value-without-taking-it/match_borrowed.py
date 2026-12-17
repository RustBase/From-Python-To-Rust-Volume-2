# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 12.9 Matching by Reference

# Code 12.9.1
nickname = "Mary"

match nickname:
    case None:
        print("hello, stranger")
    case name:
        print(f"hello, {name}")

print(f"still set: {nickname is not None}")

# Code 12.9.3
title = "draft"

if title is not None:
    title = title + " v2"

print(f"title: {title}")

# Code 12.9.5
for index, nickname in enumerate(["Mary", "John", None]):
    match nickname:
        case "Mary":
            print(f"    visitor {index}: welcome back, Mary")
        case None:
            print(f"    visitor {index}: hello, stranger")
        case name:
            print(f"    visitor {index}: hello, {name}")
