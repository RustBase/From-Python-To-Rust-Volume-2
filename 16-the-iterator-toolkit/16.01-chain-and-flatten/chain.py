# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 16.1 Chaining and Flattening Iterators

# Code 16.1.1
from itertools import chain

morning = [120, 80]
evening = [45, 300, 60]
print(f"all: {list(chain(morning, evening))}")
print(f"total: {sum(chain(morning, evening))}")
big = [o for o in chain(morning, evening) if o >= 100]
print(f"big: {big}")
print(f"morning still: {morning}")

# Code 16.1.3
from itertools import chain

morning = [120, 80]
evening = [45, 300, 60]
night = [15]
print(f"three: {list(chain(morning, evening, night))}")
lists = [morning, evening, night]
print(f"flat: {list(chain.from_iterable(lists))}")
print(f"opening: {list(chain([0], morning))}")
print(f"mixed: {list(chain(range(1, 3), morning, [7]))}")

# Code 16.1.5
from itertools import chain, count, islice

def fetch_page(page):
    print(f"fetching page {page}")
    return [f"p{page}-a", f"p{page}-b", f"p{page}-c"]

pages = (fetch_page(p) for p in count(1))
first_four = list(islice(chain.from_iterable(pages), 4))
print(f"first four: {first_four}")
