"""time.py RUNS NAME:CMD:INPUT ... -- the median wall time of each command, stdin from INPUT."""
import statistics, subprocess, sys, time

runs = int(sys.argv[1])
print("| command | median (ms) | min (ms) |\n|---|---:|---:|")
for spec in sys.argv[2:]:
    name, cmd, path = spec.split(":")
    times = []
    for i in range(runs + 1):
        with open(path, "rb") as stdin:
            start = time.perf_counter()
            subprocess.run(cmd.split(), stdin=stdin, stdout=subprocess.DEVNULL, check=True)
            if i:  # the first run warms the page cache
                times.append(time.perf_counter() - start)
    print(f"| {name} | {statistics.median(times) * 1000:.0f} | {min(times) * 1000:.0f} |")
