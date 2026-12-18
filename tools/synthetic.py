#!/usr/bin/env python3
"""Generate normalized skeletal test input, never user text."""
for n in range(120):
    z = 0.015 if n % 30 < 15 else 0.001
    print(f'{n/60:.6f},6,0.08,0.04,{z},1')
