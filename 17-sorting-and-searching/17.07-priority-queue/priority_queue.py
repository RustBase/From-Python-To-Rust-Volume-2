# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 17.7 Priority Queues

# Code 17.7.1
import heapq

tickets = [(3, "write report"), (1, "fix outage"),
           (2, "reply to email"), (1, "restart server")]
heap = []
for seq, (priority, name) in enumerate(tickets):
    heapq.heappush(heap, (priority, seq, name))
print(f"next up: {heap[0][2]}")
while heap:
    priority, _, name = heapq.heappop(heap)
    print(f"    priority {priority}: {name}")

# Code 17.7.3
import heapq

hottest = [-r for r in [21, 35, 18, 29]]
heapq.heapify(hottest)
print(f"hottest: {-heapq.heappop(hottest)}")
cities = [(21, "Oslo"), (35, "Cairo"), (18, "Reykjavik"), (35, "Athens")]
by_heat = [(-t, city) for t, city in cities]
heapq.heapify(by_heat)
while by_heat:
    t, city = heapq.heappop(by_heat)
    print(f"    {city}: {-t} C")
