#!/bin/env python3

import sys
import matplotlib.pyplot as plt
import pandas as pd

if len(sys.argv) == 1:
    f = sys.stdin
else:
    f = open(sys.argv[1])

# Preprocess CSV for graph and boxplot
graph = []
box_plot = {}
for line in f:
    (version, value) = line.split(";")
    if version not in box_plot:
        box_plot[version] = []
    box_plot[version].append(int(value))
    graph.append(int(value))

# Postprocess graph
graph.insert(0, 0)
graph = {
    'Time': range(len(graph)),
    'Value': graph
}
graph = pd.DataFrame(graph)

# Create subplots: 1 row, 2 columns
fig, axes = plt.subplots(1, 2, figsize=(10, 5))

# Graph
axes[0].plot(graph['Time'], graph['Value'], drawstyle="steps-post", linestyle='-', color='blue')
# axes[0].ylabel('Performance [ops/ms]')
# axes[0].xlabel('Time [ms]')
# axes[0].grid(True)

# Boxplot
axes[1].boxplot(list(box_plot.values()), labels=list(box_plot.keys()))
# axes[1].set_title("Box Plot")
# axes[1].set_ylabel("Values")

# Show the plot
plt.tight_layout()
plt.show()
