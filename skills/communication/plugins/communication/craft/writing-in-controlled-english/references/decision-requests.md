# Decision requests

A decision request asks a person to choose between options. The person must
understand each option before they choose. Otherwise they choose on trust, and
the answer shows nothing about what they understood. This file gives the order
of a decision request. It does not restate a section of ASD-STE100. The rules
of `references/sentences.md` and `references/descriptions.md` also apply.

| Identifier | Level | Idea |
|---|---|---|
| `decision-request` | none | A decision request follows one order, and each option has the same parts |

## decision-request

Write a decision request in this order:

1. State the decision in one sentence.
2. Say where the decision sits in what the reader knows. Start from what the
   tool or the project does today.
3. Say what blocks the work, and what the delay costs.
4. Describe each option in the same parts: what it changes now, what it
   changes later, and what it costs.
5. Give your recommendation and its reasons.
6. For each other option, say when it is the better choice.
7. End with one request. Ask the reader to choose. When a spec or a decision
   record will hold the decision, ask for one more sentence. In it, the reader
   says what the choice changes.

Describe each mechanism in concrete words before you name it. Name each
option by what it does, not by a code alone.

A spec or a decision record keeps a decision for later readers, so the
reader's understanding of that decision matters most. The sentence that the
reader writes in step 7 shows whether they understood the choice. Ask for it in
the same message as the choice. A later message is too late, because the reader
has already answered on trust.

This fragment shows the order. It leaves out the reasons and the costs. The
decision goes into a decision record, so the request asks for the sentence.

```text
Decide where the reply log of each machine goes.
Today each machine keeps its log in its own home folder.
Nothing blocks the release. Each week without a decision adds one more log to merge by hand.
Keep the home folder. Now: nothing changes. Later: each new machine adds a log to merge.
Use a shared folder. Now: each machine needs the path. Later: one log holds every reply.
I recommend the shared folder, because the logs then need no merge.
Keep the home folder if a machine has no access to the shared folder.
The decision record will hold your choice.
Choose an option, and say in one sentence what you expect it to change.
```
