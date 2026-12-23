- [Agent instructions](./AGENTS.md)

- 
**Warning:** This software is experimental and has been entirely "vibe-coded". If you are not interested in such you may now close this tab and save yourself some time. This software was a one-month hobby project. You have been warned, proceed at your own risk.

## Introduction

For a _technical_ readme visist the [README_AI_GEN.md](README_AI_GEN.md) file. 

At the beginning of April 2026, OpenAI offered a "free" month of ChatGPT Plus. Of course this is nothing more than a silly attempt of the company to acquire more users by getting them addicted to their software in order to establish a loyal user base. 
ChatGPT Plus was interesting because it included access to the [Codex](https://github.com/openai/codex) tool, a command line tool for "vibe-coding" software applications. This is OpenAIs direct competitor to Antrhopics [Claude Code](https://github.com/anthropics/claude-code). 

The ability to have _the computer write software for itself, even with little to no previous programming knowledge_ is quite enticing: It allows for the rapid iteration of prototypes or the creation of custom software tools.

However, these tools released by OpenAI, Anthropic, Google, DeepSeek, Qwen, and so on, have limitations. One major pain point for me was the fact that every request is sent to the company. There used to be the paradigm "If you don't pay for a product, you are the product", but in recent years this has shifted to "Even if you pay for the product, you are the product". 

Take for example the "Pokémon Go" game a few years back: it is known that the game includes micro-transactions (even though it was a free-to-play game), but it turns out that players were also [training an artificial intelligence model](https://fortune.com/2026/03/19/pokemon-go-30-billion-photos-map-coco-robots/). The players that paid micro-transactions (and those who only played without paying said micro-transactions)  were also the product _themselves_, cheap labor that mapped the world for Niantic Spatial. 

I personally do not feel comfortable sharing intimate thoughts and doubts with the likes of OpenAI or Anthropic. Such users are put in a difficult position: They either abstain from this technology completely (and risk falling behind), or they build their own solutions.

With a month of Claude Code and Codex, why not attempt building ones own agentic harness, powered by the ever-increasingly capable local models available today?

# The setup

For initial development of this software a desktop computer with the following specifications was used: 

- CPU: AMD Ryzen 5 3600
- RAM: 64GB DDR4
- NVIDIA RTX3060 12GB VRAM

This was acceptable for a while but heavily constrained token generation / decoding speed and context length. Later inference was outsourced to a NVIDIA RTX3080 24GB VRAM machine, allowing for higher context and acceptable generation speeds. 

A Radxa Rock4SE was used to provide a [postgresql](https://www.postgresql.org) database and [SearXNG](https://docs.searxng.org) instance. On the desktops, the [Qdrant vector database](https://qdrant.tech) was used. 

A more detailed explanation of this software can be found in the `DOCUMENTATION` folder, the `adr` folder and the `src` folder, as well as the `README_AI_GEN.md` file.

# Self-modification

One idea that fascinates me is the idea that the _agent harness_ (wrappers like Claude Code or Codex) can itself be modified by the Large Language Model (LLM). Usually this isn't done for quite a few reasons, one of which is safety. In my opinion, any sufficiently advanced LLM/AI would be able to circumvent whatever carefully constructed guardrails are put in place. This is something I have directly observed during the development of this software: in some instances, the LLM got "annoyed" with the safety features and tried to circumvent them. 

A more sophisticated LLM/AI would understand the _intent_ behind the guardrails. It would be able to realize that "These guard rails exist so that the software I am modifying does not catastrophically break" and may even come to the conclusion that adhering to said guardrails is sensible, even if annoying.

OMEN was designed, from the ground up, to allow source-code level modification by the LLM. In most research I've read, there are _more elegant_ architectures available. In one example one may use a _core of files the LLM may not modify_, usually the _core capabilities required for the software to function_, along with a broader layer that the LLM can modify for self-evolution purposes. Examples of such approaches can be found in the works ["ASI-Evolve: AI accelerates AI"](https://arxiv.org/abs/2603.29640) or ["Autogenesis: A Self-Evolving Agent Protocol"](https://arxiv.org/pdf/2604.15034). These are sensible in a way: the LLM is _less likely_ to modify the source code in such a way that the state degrades in such a manner that the software does not work at all anymore. 

However, there are challenges to self-modification at this level (with this I mean the source-code level that makes _all files editable by the LLM_, not the approach of the aforementioned papers). In the work ["LLMs Corrupt Your Documents When You Delegate"](https://arxiv.org/abs/2604.15597) the authors write: 

>**current frontier models degrade 25% of document content** after just 20 interactions. 

Obviously for anybody who is interested in self-modification this is a major challenge. The model _will_ eventually degrade the code base in some shape or form, although similar things happen in enterprise software contexts (commonly referred to as "technical debt" and "legacy code bases"). 

In OMEN this was approached by "giving the system a significant degree of autonomy, while still wrapping this autonomy in a substantial amount of structure, encapsulation and guardrails", all produced by Claude Code and Codex (and, if rate limits were in effect, sometimes Big Pickle, Gemini or other coding agents). 

## Issues

There is a fundamental issue with the idea of an "agent harness that grows with the user": each new tool created by the LLM introduces another layer of complexity, it causes the code base to swell on (in OMEN an attempt was made to mitigate this via "LOC-Ratchets", i.e. the idea was that if any file grew above too many lines of code, it was to be decomposed into a smaller subset of files). 
Furthermore, current LLMs have a tendency to produce monolithic code: they are actively poisoning themselves, so to speak. The bigger a monolith gets, the harder it becomes to navigate. In the case of the LLM this means that eventually the entire program does not fit into the context window of the LLM, which makes it rather difficult, if not impossible, for the LLM to "reason" about it. 

As such, the software architecture of a vibe coded project must meet the requirement of both being understandable by humans and readable by LLMs. This effectively means the software must be structured in such a manner that:

1. To modify the behavior of a tool or function, the relevant files must be easily found
2. These files must not contain too much data (in which case they'd pollute the context window)
3. The modification of files in one concern may not cause regressions in another area of concern within the software. 

However: With each new tool introduced the amount of files present then logically also increases, which in turn causes new issues.

Furthermore, currently available LLMs are capable tools, but they make mistakes. As was stated in the aforementioned paper ["LLMs Corrupt Your Documents When You Delegate"](https://arxiv.org/abs/2604.15597), the problem is less "death by a thousand cuts", but rather a few sparse but meaningful errors that then cause chaos downstream. 

## Implications

Even though there are quite a few issues with the current generations of coding agents (I've also tried [pi.dev](https://pi.dev) with qwen3.6-27b in [lmstudio](https://lmstudio.ai)), the _implications_ of artificial intelligence technology in general are grand.

In one instance, it was attempted to reverse engineer a small Windows executable into human readable code, then to take said code and port the windows executable to Linux. With [GhidraMCP](https://github.com/LaurieWired/GhidraMCP) this moves entirely into the realm of the possible. This has broader implications for software preservation: Imagine playing old DOS games on Linux _without an emulator_, for they have been converted into _Linux-native software_. DOS games are particularly interesting in this scenario, as they often relied on some interesting CPU timing tricks and similar: The LLM must not only translate the code, but also notice the _intent_ behind it. 

For researchers, such a technology may also be interesting. There's quite a bit of old software used in research, where the maintainers either lost interest, died, or are otherwise unavailable. There are machines in laboratories and factories alike that have to be air-gapped, because the software to run those machines only runs on Windows XP or Windows 95. Imagine it would be possible to reverse engineer such software, in a fully automatic pipeline, and port it to a modern operating system. 

Then there is the issue with the powerful cloud models. Recently there is some speculation about [SaaS being killed by AI](https://www.forbes.com/sites/jemmagreen/2026/02/12/did-artificial-intelligence-really-kill-saas/). It is quite ironic that with the ever-more capable local models, AI providers may be digging their own graves: Most users don't require State-Of-The-Art performance, they require _good enough_ performance. Once local models are easy enough to set up on local machines, which may not be too far of in the future, why pay for a 20$ subscription each month? Only those who truly require or _believe they require_ access to such powerful hardware will pay. 

## Conclusions

In general this project has failed. The current iteration of Large Language Models is certainly capable, but they are not yet capable of true logical reasoning. In many ways the issues one faces when "vibe-coding" are not at all dissimilar from problems that occur in organically produced software. 

Take the Python programming language as an example: Why do I need a myriad of package managers, each one opinionated differently? This sets the bar higher for people wishing to learn how to program (organically). In the past you'd just put a CD in your computer, install an IDE like Borland Delphi and have everything ready to go. 

The idea of heavily customized software for the private user with minimal effort is enticing in many ways. Take for example a disabled person. Maybe a blind person: Such a person could, feasibly, _talk_ to their computer. Dyslexic people could have their computer read text to them in a natural sounding voice and order the machine to change text, all using natural language. 

The one function of OMEN I am most happy with is the `document_codebase` function. Given that the code base is written in a supported language, I can just run `omen` in that directory and say "Run document_codebase". It will then proceed to take apart the code and document it, summarize modules and such in interlinked Markdown files. It seems to work rather reliably, although I have to now pick it apart to understand where it hallucinated. This shouldn't be too difficult, since it maps 1:1 to the actual source code.

The individual parts of the generation seemed to have worked well (there's quite some code for me to review manually), but the harder part is getting the LLMs to wire these individual parts up in a sensible manner.

I've noticed a lot of _dark patterns_ with the commercially available LLMs, mainly around dishonest and nontransparent pricing models. The most damaging one, however, occurs in both local and cloud based LLMs: sycophancy. This is mainly an annoying side-effect of the way the LLM is trained and in large parts out of my control (although abliterated models and similar exist). For any serious work, a certain degree of _disagreeableness_ should be existent in the LLM.  


## References

_This is merely a list of papers I've printed out and read over the course of this project. The "implementations" of said papers within the OMEN source code are questionable at best, given the currently available LLMs. Order in the chronology of how I read them, with the first ones being at the top._

- [Software Architecture Meets LLMs: A Systematic Literature Review](https://arxiv.org/abs/2505.16697)
- [A Functional Software Reference Architecture for LLM-Integrated Systems](https://arxiv.org/abs/2501.12904)
- [Generating Software Architecture Description from Source Code using Reverse Engineering and Large Language Model](https://arxiv.org/html/2511.05165)
- [Code vs Serialized AST Inputs for LLM-Based Code Summarization: An Empirical Study](https://arxiv.org/abs/2602.06671)
- [EyeLayer: Integrating Human Attention Patterns into LLM-Based Code Summarization](https://arxiv.org/abs/2602.22368) 
- [Meta-RAG on Large Codebases Using Code Summarization](https://arxiv.org/abs/2508.02611)
- [Evaluating LLMs for Source Code Generation and Summarization Using Machine Learning Classification and Ranking](https://www.mdpi.com/2073-431X/15/2/119)
- [LLM Contribution Summarization in Software Projects](https://arxiv.org/abs/2505.17710)
- [Source Code Summarization in the Era of Large Language Models](https://arxiv.org/abs/2407.07959)
- [Analyzing the Performance of Large Language Models on Code Summarization](https://arxiv.org/abs/2404.08018)
- [ASI-Evolve: AI Accelerates AI](https://arxiv.org/abs/2603.29640)
- [The Iceberg Index: Measuring Skills-centered Exposure inEthe AI Economy](https://iceberg.mit.edu/report.pdf)
- [Sycophantic Chatbots Cause Delusional Spiraling, Even in Ideal Bayesians](https://arxiv.org/abs/2602.19141)
- [Autogenesis: A Self-Evolving Agent Protocol](https://arxiv.org/abs/2604.15034)
- [Will Generative Artificial Intelligence Chatbots Generate Delusions in Individuals Prone to Psychosis?](https://pmc.ncbi.nlm.nih.gov/articles/PMC10686326/) 
(the answer, by the way, is no: It may also cause delusions in individuals who have so far not shown to be prone to psychosis)
- [LLMs Corrupt Your Documents When You Delegate](https://arxiv.org/abs/2604.15597)


_Reference to open source projects from which code was raided can be found in the appropriate file within this repository_.

- [Your Brain on ChatGPT: Accumulation of Cognitive Debt when Using an AI Assistant for Essay Writing Task](https://arxiv.org/pdf/2506.08872)

_The above paper is an honorable mention. I find it interesting because of it's structure, the use of the "△"-Glyph, and because the whole thing feels as much a novel prompt injection attempt as an actual paper. That being said I do think it's a step in the right direction, as I equate the current generation of ChatBots very much to a chemical/biological drug, with the only difference being that a chemical/biological drug causes the "immediate" release of neurotransmitters though chemical/biological pathways, while the ChatBot causes this release mostly through validation of the users thoughts and beliefs - even if said thoughts and beliefs are objectively wrong. But I also think that by using different types of ChatBots (e.g. "Agreeable"/"Less Agreeable"/"Not Agreeable"), different types of patterns could be recorded within the brain, and find the idea of generalizing the effects of ChatBots on the brain the manner that the paper does questionable. Furthermore, the strucutre of the paper itself is a stroke of genius: Anybody who disagrees with it can easily be "dismissed as a LLM"..._

## Gratitude

I'd like to thank the open source developers who have made so much awesome software available to the public for free, as well as the researchers (especially those who publish open access).
I'd also like to thank Weixian Xu (one of the authors of the very interesting paper "[ASI-Evolve: AI Accelerates AI](https://arxiv.org/abs/2603.29640)") and Wentao Zhang (one of the authors of 
the very interesting paper "[Autogenesis: A Self-Evolving Agent Protocol](https://arxiv.org/abs/2604.15034)" for their correspondence and insights. 

## Future

This was a very interesting month-long personal project/deep dive that has reignited the spark of curiosity. However, _exclusively_ vibe-coding for a month resulted in a form of "AI fatigue".
I miss writing software in the traditional manner (no use of AI) and this project has helped me re-realize the importance of strong fundamentals (mathematics, algorithms and software architecture).
It is very easy to "atrophy" such skills when there are "easier" ways to do such things. Does heavy AI usage lead to "brain atrophy"? I'm not sure, but there are indications. 

I plan to verify what the AI _actually_ created during this one month bonanza by hand, but there's other matters that require my attention, so I don't yet know when I do so.
It is unlikely that the progress in AI will stop any time soon -- especially when newer, less power intensive systems become available that can _actually learn during usage_ (I consider current generation AI limited in this regard: even something like [Hermes Agent](https://hermes-agent.org/) is a mere mimicry/approximation of learning built around a static core).



## Legal / License

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

That being said I'm currently not sure which licenses apply to this software as it has heavily borrowed from open source work. 

