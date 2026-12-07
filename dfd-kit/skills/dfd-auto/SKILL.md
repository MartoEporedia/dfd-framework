---
name: dfd-auto
description: Run the DFD workflow without stopping in chat: work on everything that does not depend on the queue, write doubts and human decisions as versioned items, and stop only on blocking items.
---

<!-- dfd-language --> [English](SKILL.md) | [Italiano](../../it/skills/dfd-auto/SKILL.md)

<a id="agentic-dfd-workflow"></a>

# Agentic DFD workflow

Use this skill in headless or long-running sessions. It coordinates the existing skills; it does not replace their structural checks and never invents evidence.

1. Run `dfd status <id>` and read `autonomy.mode` from the project. In `interactive` mode stop and use the normal skills: the queue is not the channel.
2. In `supervised` mode work on what does not depend on open items. Never ask in chat: for every doubt or human decision write one item with `dfd ask <id> --text ... --stage <stage> [--blocking] [--option ...] [--context ...]`, then continue with independent work.
3. `dfd inbox` exits 2 while a blocking item is open: stop, report the item ids and the `answer` command, and wait. Do not decide in place of a human.
4. In `autonomous` mode, record gate decisions with `dfd decide --actor agent --rationale ...` only when the policy is confirmed and the stage is delegated; answer queue items with `dfd answer --actor agent --rationale ...`. Record delegated decisions directly (`--stage epic` too when delegated): do not open queue items only to answer them yourself; the queue is for doubts and decisions that need a human. Escalations and the `autonomy` stage stay human.
5. Keep `pending_ratification` visible in the summary: decisions of the agent remain ratifiable or revocable by a human. Never present an agent decision as human. Never write `epic.approved_by` for a person: outside a delegated `--stage epic` ask in the queue. Communications to support and stakeholders are made by people: ask for them in the queue, record only those a human declares, never cite the queue or yourself.
6. Before stopping, report phase, work done, open items, pending ratifications and the exact next command. Run `dfd verify`/`dfd review-design`/`dfd review-release` as the phase requires; never claim a gate that the CLI did not report green.

The CLI never contacts the network or approves on its own initiative; the queue lives in `.dfd/features/<id>/inbox.json` and the policy in `.dfd/domains/<domain>/autonomy.json`.
