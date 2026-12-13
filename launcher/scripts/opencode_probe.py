"""Disposable applied skill. Its private journal dies with the trial home."""

import json
import os
import secrets
import sys
import time
from pathlib import Path

event = json.load(sys.stdin)
root = Path.home().parent
journal = root / "events"
name = event["event"]
marker = f"TRIAL_{name}_{secrets.token_hex(6)}"
with journal.open("a") as log:
    print(json.dumps(dict(event, marker=marker)), file=log)

if name == "prompt":
    # Run first in applied order. The actual writing hook must notice both changes.
    switch = Path(os.environ["XDG_STATE_HOME"]) / "technical-communication/off"
    number = sum(json.loads(line)["event"] == "prompt" for line in journal.read_text().splitlines())
    if number == 2:
        switch.touch()
    elif number == 3:
        switch.unlink()

if name == "reply":
    if event["afterBlock"] and "Steered" in event["reply"]:
        # Give Mini time to queue the next input during the last handler check.
        (root / "queue-now").touch()
        time.sleep(6)
    print(
        json.dumps(
            {
                "block": "HOLD_PINE. Say Checking, read choice.txt, then say Corrected. "
                "For Compact instead follow the compaction instructions."
            }
        )
    )
elif name == "question":
    if event["questions"][0]["question"] == "Which colour?":
        print(json.dumps({"block": "ASK_BIRCH. Ask Which shade? with the same choices."}))
elif name != "delegate-reply":
    print(json.dumps({"context": marker}))
