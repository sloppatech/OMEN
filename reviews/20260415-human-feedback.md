# Project review

Reviewed by LLM: None  
Status: **Open**

---

## Summary

The OMEN suite is mostly functional, yet there are minor bugs that 
make the software difficult to use.

---

## Functional bugs

- LLM conflates user and LLM. Possibly due to low context. 
- Higher context makes the UI slower - ARCHON architecture should specifically prevent this
- ctx_status in UI shows a percentage ... of what? Qwen3.5-35b-a3b/OMEN concluded it may be how much is compressed, not how much context is remaining? Clarify.

## UI Bugs

- UI is due for a rework, especially in overlays: Must be more consistent. E.g. "Security->Add command" is only usable when using the "a" button
- In health overview, there's multiple key buttons: Should be selectable with arrow keys + enter instead
- I think it's time to fix the "nuclear spinner": 1. should not be hard coded; theme file should decide 2. the character should rotate somehow if possible
(the previous version of "/" and "\" and "|" to create the illusion did not work out well. The character itself should rotate!)

## UI Layout

UI Layouting could be clearer. File pane stays (useful)! Tool, Debug and Artifact pane have shown different usability:

1. Tool pane is useful, but it should be possible to click on a tool to either execute it or have an overlay show the full command in structure manner
2. Debug, Artificat, and Chat pane need clearer seperation of concern: The output of [Relevant Context] should no longer be appended into the Chat Pane, it belongs 
to Debug

---

## General
Project is developing into a very promising direction. With future eval-loops implemented the project may be soon ready to release. 


## Other considerations
"Sycophancy" is an ongoing threat to model and user. Personally I'd prefer a model that writes "Has narcissistic tendencies" into a profile of the user than one that
feeds into such tendencies. I have read that OpenAI was considering to make such profiles accessible to users, but decided against it. OMEN has no incentive structure,
this should maybe be a toggleable feature (i.e. "Create & Show User profile [ ]"). A risk assessment from LLM perspective is in order here. 

Some new data was collected by interacting with OMEN. Claude should take a look! 
