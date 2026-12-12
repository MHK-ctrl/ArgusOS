---
name: Feature request
about: Propose a capability, with the privacy and security impact considered
labels: enhancement
---

## Problem

What can you not do today? Describe the user-visible problem, not the implementation.

## Proposed behaviour

What should ArgusOS do? Where in the UI / CLI?

## Scope check

- Does this require a new **capability** (filesystem, network, process, clipboard, application launch)? If yes, which,
  and with what scope limit?
- Does it send data off the machine? If yes, how is that disclosed and made opt-in?
- Does it run continuously in the background? If yes, why is that necessary?
- Does it require a model download or GPU? If yes, it must be optional and warned about.

## Alternatives

What else could solve the problem, and why is your proposal better?

## Roadmap fit

Which phase in `ROADMAP.md` does this belong to? If it is not on the roadmap, say why it should be added.
