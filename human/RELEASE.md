# OMEN

OMEN is a vibe-coded agentic harness software using the [Rust Programming Language](https://rust-lang.org/), with a strong focus on local AI inference. It is a mere hobby project created over the course of one month using mostly Anthropics [Claude Code](https://github.com/anthropics/claude-code) and OpenAIs [Codex](https://github.com/openai/codex) agents (Sonnet-4.6 and GPT-5.4 respectively). 

# Warnings

As a vibe-coded software this software is currently **unverified**. It is **not intended** for production usage or usage by "**AI hype bros**", but merely an **experiment** in **self-modifying agentic harnesses**. As such it carries inherent risks, as it _technically_ allows an LLM to modify the harness at a source-code level (This is what one may consider "Level 1" modifications, i.e. harness/ecosystem modifications. Level 2 would be the modification of artificial intelligence systems like, but _not necessarily_ Large Language Models, by artificial intelligence systems. E.g. "New AI being trained by AI"). 

# Considerations

1. Rust was chosen as a language because of the compiler output, which is rather nice and useful to human and machine alike. 
2. Software architecture / engineering is _very_ important for LLM-based workflows, as the currently available LLM models have a tendency to create monoliths
3. The LLM is given a significant amount of control, it would be wise to run this in a virtual or dedicated machine (after all, the goal is to allow source-code level modification to the LLM in a somewhat guided manner)
4. This is heavily built around the idea of "local first" with hardware constraints.  

# Limitations

This project was born out of curiosity, it is not intended as a _scientific_ study, simply an attempt to see how much can be done with current local models in this space. It is strongly based on [Mistral](https://mistral.ai/models), [Qwen](https://huggingface.co/Qwen) and [Gemma](https://ai.google.dev/gemma/docs/core) models, which so far have produced promising but not entirely acceptable results. 

# Discoveries

Current LLMs have a strong bias towards creating monoliths. This is particularly problematic for LLM-based workflows: A monolith, to understand, requires the LLM to read the entire thing to "understand" it. Since LLMs don't delete code often (with the exception of commercially available models), this leads to a situation where the LLMs context window becomes "polluted" with unnecessary code/tokens. Software architecture considerations can lessen this effect, but it will be always an ongoing fight to keep the LLM from producing new monoliths elsewhere in the code base.

Most code bases have to grow in some way by nature; e.g. the introduction of new features will cause the code base to swell. This is a problem in _human_ software development as well, especially enterprise software. I'm not sure yet if AI is capable of resourcefully recombining / reusing existing code for such things.

Since this was vibe-coded with the aforementioned commercial agents, I've noticed many [dark patterns](https://en.wikipedia.org/wiki/Dark_pattern) concerning the use of those. They work in a combination of a five hour rolling window (you can only produce so much "per session") and weekly limits (you can only produce so much "per week"). This creates a feeling of "under-utilization" and not getting "ones moneys worth" if it said budgets aren't used up. It should be noted here that I did not pay for Codex (ChatGPT Plus), as this was part of a "free" promotion (the subscription to which I immediately cancelled after signing up for it, giving me a "free" month of Codex). 

Furthermore, it has become increasingly apparent to me that "[sycophancy](https://en.wikipedia.org/wiki/Sycophancy)", something I suspect to emerge as a side-effect from "[Reinforcement Learning with Human Feedback](https://en.wikipedia.org/wiki/Reinforcement_learning_from_human_feedback)" may be detrimental to the performance of coding agents. It is rather similar to a situation where a human leader is surrounded by a group of "yes-men" and implements the stupidest possible solution that is to the benefit of nobody, as said "leader" is incapable of critical thought (it does not matter here if this human is a political leader or a business leader or whatever, it only matters that said human becomes uniquely unqualified for the position and consequentially even previously good systems become corrupted by technical debt, among other things).

Another issue is the _lack of training during inference_. This makes it difficult to make truly self-improving systems, as the LLM is incapable of learning, retaining and recalling new skills. In current systems this is often done with a "SKILLS.md" file, which presents a mimicry of "Skill transfer", but the underlying LLM is - in the most cases - incapable of _actually_ internalizing the new skill. Giving that training is compute expensive, for most current consumer/prosumer setups the modification of LLMs (or other types of neural software architectures) is a difficult and limiting affair. 

OMEN was made with a "research and raid" philosophy: 
1. Identify weak points
2. Search for open-source software that addresses said weak points in it's code base
3. Search for research articles that address said weak points
4. Assimilate the software by translating it into rust

I'm not entirely certain this approach worked (but I did get to read many recent papers within this field of research, although I'm not sure I fully understood some of them. Crazy stuff!), as I'm not even sure if an LLM can truly comprehend / understand such research papers. 

During the development I did not look at the code (aside from skimming it and reading the outputs / plans of the LLM), which is why there is a warning further up in this file, as I have not yet been able to verify the code myself (by human hand without AI assistance). My suspicion is that while there are many cool features implemented, they may not be "wired up" to a sufficient degree / underutilized. 

Using Rust was great for the code (due to the nice compiler complaining about stupid code), but may have proven to be difficult down the line, as most LLMs are not that good at it - they're much better with [Python](https://www.python.org/). Yet python is an interpreted language, a compiled one has some benefits that would be lost by switching to python.  

# Dark Patterns

It's no secret that current AIs are sycophants, but especially with commercial AI software there are unethical things I do not agree with:
 
- When canceling Claude Pro (acquired by gift card), this led to a subscription. I did not want a subscription, I wanted **exactly one month** of Pro. I now have one **extra month** of Claude Pro which I **did not want**. 
- The five hour rolling windows / weekly limits
- Constant farming of user engagement: "If you want I can also do X or Y" or similar responses when the LLM completes a task. 
- Overly strong agreeableness
- The potential for manipulation of the masses (compare this with the curios case of gpt-4o that has, sadly, resulted in tragedy)
- Release of models with known issues (e.g. the aforementioned gpt-4o)

There are of course more, but these are major pain points I've had when using these agents for a month. Note that some of these are not "AI-native" problems, but have existed for a long time, especially in software products provided by US tech firms.

# Promising directions

I think that a stronger focus on software engineering / architecture may be beneficial for coding agents in general, [pi.dev](https://pi.dev) or [Hermes Agent](https://hermes-agent.org/de/) are particularly interesting here. Research into AI systems that can train during inference is being conducted (e.g. "neuro-symbolic", "predictive coding" and similar concepts). 

One particularly useful thing in OMEN, I think, is the document_codebase feature. It maps 1:1 onto existing source code and produces documentation for a code base (given the correct tree-sitter/LSP is available) by extracting symbols (`fn`, `enum`, `struct` etc). I'm not certain yet how accurately the generated documentation reflects _what the code actually does_, this can only be done by humans (and I'm not yet good enough at Rust, but I'll try anyways). 

# Other

Technical information can be found in the [[README_AI_GEN.md]]. To use OMEN locally, I recommend the following: 
1. A rapsberry pi or equivalent SBC to run postgresql and SearXNG
2. A Virtual Machine with GPU pass-through (as OMEN is capable of running an LLM sidecar)
3. A dedicated host machine for larger models (only to run inference) 

# Legal / Licensing

