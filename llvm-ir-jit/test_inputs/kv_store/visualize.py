#!/bin/env python3

import sys
import matplotlib.pyplot as plt
import pandas as pd

if len(sys.argv) == 1:
    f = sys.stdin
else:
    f = open(sys.argv[1])

input = []
for line in f:
    (_, value) = line.split(";")
    input.append(int(value))


input.insert(0, 0)

# Sample data: dates and corresponding values
data = {
    'Time': range(len(input)),
    'Value': input
}

# Create DataFrame
df = pd.DataFrame(data)

# Plotting
plt.figure(figsize=(10, 5))
plt.plot(df['Time'], df['Value'], drawstyle="steps-post", linestyle='-', color='blue')

# Customize plot
plt.ylabel('Performance [ops/ms]')
plt.xlabel('Time [ms]')
plt.grid(True)
plt.tight_layout()

# Show the plot
plt.show()
