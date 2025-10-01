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
axes[0].set_ylabel('Performance [ops/ms]')
axes[0].set_xlabel('Time [ms]')

# Boxplot
box_plot = axes[1].boxplot(list(box_plot.values()), tick_labels=list(box_plot.keys()))
axes[1].set_xlabel("Phase")

for i, median_line in enumerate(box_plot['medians']):
    x, y = median_line.get_xdata(), median_line.get_ydata()
    median_val = y[0]
    axes[1].text(x= (x[0] + x[1]) / 2, y=median_val + 1,
                 s=f'{median_val:.2f}', ha='center', va='bottom', fontsize=9, color='black')


# Show the plot
plt.tight_layout()
plt.show()
