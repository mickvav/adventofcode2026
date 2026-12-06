#!/usr/bin/env python3
#
# identify 3 most common elements in the list
#

from collections import Counter

with open("input.txt", "r") as f:
    lines = f.readlines()
    c = Counter(lines)
    mc = c.most_common(3)
    res = int(mc[0][0]) * int(mc[1][0]) * int(mc[2][0])
    print(res)
    b = [e for e in c.items()]
    b.sort(key = lambda x : x[1])
    res2 = int(b[0][0]) * int(b[1][0]) * int(b[2][0])
    print(res2)
