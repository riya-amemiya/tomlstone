import subprocess
import sys

base, head, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])
best = {"base": {}, "head": {}}
for turn in range(rounds):
    sides = [("base", base), ("head", head)]
    if turn % 2:
        sides.reverse()
    for side, path in sides:
        out = subprocess.run([path], check=True, stdout=subprocess.PIPE, text=True).stdout
        for line in out.splitlines()[2:]:
            key, *times = (cell.strip() for cell in line.strip("|").split("|"))
            old = best[side].get(key, [float("inf")] * len(times))
            best[side][key] = [min(pair) for pair in zip(old, map(float, times))]

print(f"Least microseconds of one call in {rounds} runs of each side, run in turn. Speed above 1 means the head is faster.")
print()
print("| Row | base | head | Speed | `toml::Table` | Speed against `toml::Table` | `DeTable` | Speed against `DeTable` |")
print("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
for key, (new, table, borrowed) in best["head"].items():
    old = best["base"][key][0]
    print(
        f"| {key} | {old:.2f} | {new:.2f} | {old / new:.2f} | {table:.2f} | {table / new:.2f}"
        f" | {borrowed:.2f} | {borrowed / new:.2f} |"
    )
