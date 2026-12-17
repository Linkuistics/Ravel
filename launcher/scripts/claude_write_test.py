"""Faults in request history which a successful stream alone cannot detect."""

import copy
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from claude_write import check_history

outputs = ["marker 1\nfinding", "marker 2"]
results = [
    {"type": "tool_result", "tool_use_id": name, "content": f"created {name}"}
    for name in ("enabled", "disabled")
]


def history() -> list[list[dict]]:
    turns = []
    messages = []
    for index, name in enumerate(("enabled", "disabled", "denied")):
        messages.append({"role": "user", "content": f"Write fixture {name}.md."})
        turns.append(copy.deepcopy(messages))
        if index == 2:
            break
        messages.append({"role": "user", "content": [results[index]]})
        context = {"role": "system", "content": [{"type": "text", "text": outputs[index]}]}
        messages.append(context)
        turns.append(copy.deepcopy(messages))
        context["content"] = outputs[index]
        messages.append(
            {
                "role": "user",
                "content": [
                    {"type": "tool_result", "tool_use_id": f"read-{name}", "content": "read"}
                ],
            }
        )
        turns.append(copy.deepcopy(messages))
    return turns


def holds(requests: list[list[dict]]) -> bool:
    return check_history(requests, results, outputs, ["read-enabled", "read-disabled"])


assert holds(history())
for stage in (1, 2, 3, 4, 5, 6):
    sample = history()
    sample[stage].pop(2)
    assert not holds(sample), stage
sample = history()
sample[1].append(sample[1][-1])
assert not holds(sample)
sample = history()
sample[1][1]["content"][0]["content"] += " truncated"
assert not holds(sample)
sample = history()
sample[1][-1]["role"] = "assistant"
assert not holds(sample)
assert not holds(history()[:-1])
assert not holds(history()[:2] + history()[3:])
