import json
from pathlib import Path
from baseline.reference import align

case = json.loads((Path(__file__).parent.parent / "fixtures/cases.json").read_text())
records = [{"station": item["station"], "sample_rate_millihz": case["aligned"]["sample_rate_millihz"], "start_ns": case["aligned"]["start_ns"], "samples": item["samples"]} for item in case["aligned"]["stations"]]
rows = align(records)
assert [row["timestamp_ns"] for row in rows] == case["aligned"]["expected_timestamps_ns"]
assert rows[case["holdout_index"]]["values"] == [3, 5]
try:
    align([records[0], {**records[1], "station": records[0]["station"]}])
except ValueError as error:
    assert str(error) == "duplicate station"
else:
    raise AssertionError("duplicate station must reject")
print("earth-unmuted: independent timestamp/alignment oracle PASS")
