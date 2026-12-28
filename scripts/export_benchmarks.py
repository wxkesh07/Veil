"""Export Criterion estimates, preserving benchmark identifiers and nanoseconds."""
import csv
import json
from pathlib import Path

root = Path("target")
output = Path("benchmarks/results.csv")
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for path in sorted(root.rglob("criterion/**/new/estimates.json")):
    result = json.loads(path.read_text())
    estimate = result["mean"]
    rows.append({
        "benchmark": "/".join(path.parts[path.parts.index("criterion") + 1:-2]),
        "mean_ns": estimate["point_estimate"],
        "lower_ns": estimate["confidence_interval"]["lower_bound"],
        "upper_ns": estimate["confidence_interval"]["upper_bound"],
    })
if not rows:
    raise SystemExit("No Criterion results exist; run the benchmarks first.")
with output.open("w", newline="") as file:
    writer = csv.DictWriter(file, fieldnames=list(rows[0]))
    writer.writeheader()
    writer.writerows(rows)
print(f"Exported {len(rows)} measurements to {output}")
