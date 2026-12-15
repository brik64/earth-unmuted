def align(records):
    if not records:
        raise ValueError("empty")
    rate = records[0]["sample_rate_millihz"]
    start = records[0]["start_ns"]
    if rate <= 0 or any(r["sample_rate_millihz"] != rate for r in records):
        raise ValueError("sample rate")
    if any(r["start_ns"] != start for r in records):
        raise ValueError("start")
    if len({r["station"] for r in records}) != len(records):
        raise ValueError("duplicate station")
    if len({len(r["samples"]) for r in records}) != 1:
        raise ValueError("length")
    step = 1_000_000_000 // rate
    return [{"timestamp_ns": start + step * i, "values": [r["samples"][i] for r in records]} for i in range(len(records[0]["samples"]))]
