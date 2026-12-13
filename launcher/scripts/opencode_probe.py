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
    # Give the write instruction only after the first reply has reached the check.
    if event["reply"].strip() == "Compact":
        correction = (
            "Say Checking exactly once without punctuation. "
            "Write pine to pending.txt in a separate tool call. "
            "Wait for the write result before requesting any reads. "
            "Then reread the delivery record, both guides and both resources one file at a time. "
            "Finish all five reads even if I steer. Use no other visible text until I steer."
        )
    else:
        correction = "Say Checking, read choice.txt, then say Corrected."
    print(json.dumps({"block": "HOLD_PINE. " + correction}))
elif name == "question":
    if event["questions"][0]["question"] == "Which colour?":
        print(json.dumps({"block": "ASK_BIRCH. Ask Which shade? with the same choices."}))
elif name != "delegate-reply":
    print(json.dumps({"context": marker}))
