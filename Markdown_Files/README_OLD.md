# OMEN

**This is a highly experimental software with known and unknown bugs** 

I'm currently waiting for a 8TB HDD to arrive, as I have run out of storage space on my computer. Without suchs, I cannot continue with the rented GPU experiment.
Also, rate limits are being approached for this week. 

This is the GitHub repository for the OMEN self-modification LLM agent harness. More details to be found in the README_AI_GEN.md file. 

# Decisions

OMEN is based on Rust as I did not want to use an interpreter runtime like Python (too many possible errors for self-mod, strict rust compiler will complain and give nice error messages that work
rather well with LLMs). 

OMEN was developed using LMStudio as an inference backend. Recently, the code that is utilized to connect to the inference backend has been refactored to be more general / less LMStudio dependent. Thus _any_ OpenAI-Compatible inference backend (Ollama, vLLM, etc) should work. Some features, especially "Model unloading/loading" may not work as well in those backends, they have not yet been tested. 

It should be _relatively easy_ to write adapters for other tools than the stack I have used for development. 

My stack: 
- NVIDIA RTX3090 with LMStudio for inference
- Radxa Rock4SE running [dietpi](https://dietpi.com) for Postgresql & SearXNG (the former can be installed via `dietpi-software`, the latter from the shell script provided on [their website](https://docs.searxng.org) ). 
- Qdrant vector database on the aforementioned NVIDIA RTX3090 PC, as to my knowledge, Qdrant does not provide ARMv8 packages yet (and I didn't want to compile it myself)


# Access

I've decided to provide access to researchers since I believe in the spirit of cooperation. Only if researchers figure out less resource-hungry LLM frameworks (i.e. solving the _backpropagation_ issue)
can I truly run LLMs unimpeded by rate limits, corporate overreach and prying eyes (e.g. for developing propietary tech). However, I will hold off releasing this software to the public until the 
1st of May, 2026. In the meantime, if somebody requires access, please send me an email (GitHub username, who that person is and why they need access) and I will respond at my earliest convenience. 

# Research & Raiding

OMEN was developed with the "Research & Raid" philosophy. This means: 
1. Research available papers and software
2. If there is any research that may coincide with the goals of OMEN, it is assimilated.
3. If there is any software with components that make sense in OMEN, it is downloaded, translated to rust and assimilated.

This is done out of multiple reasons, the main one being that open source software tends to have good code - the model does not need to reinvent the wheel, just translate code to another programming language, which works reasonably well I'd say (and saves significantly on compute). 

# Caveats

This project has been entirely vibe-coded within a few weeks. There are bugs (e.g. sometimes there are model loading issues, the "nuclear" sign on the bottom is supposed to spin while generating, etc). 
However, I still believe that this software may be used to gain further insights into software architecture patterns that may be useful for self-modifying agent systems. OMEN does not have a core of 
files that the agent cannot modify. Instead, any modificaitons must go through a series of gates (should be possible to disable using the "Unsafe SelfMod" toggle). 
More work is necessary to get the project to where I want it to be, but it's in a state where I believe it may be useful as an inspiration to researchers. 

# Further research

My experiments with the RTX3090 (24GB VRAM) and Qwen3.5-35b-a3b/Devstral-small-2 have yieleded acceptable results in self-modification (a simple test - make the Security settings menu items "Require
Confirm" and "Restrict to CWD" dynamically updated). I believe I may have reached the limit of what is possible with the models I can currently run. I have not get tested Gemma (LMStudio 4.10 update
has been rather broken on my machine and I had to revert to 4.8.x), it has too many tool calling issues at the moment. It may be a capable contender. 

I believe it should be possible to modify this software to run with rented GPU for inference (as I don't have access to the 10k + contacts required to obtain  a [Furiosa RNGD](https://furiosa.ai), 
[DGX Spark](https://www.nvidia.com/en-us/products/workstations/dgx-spark/) , Mac Mini or other stronger inference hardware). 


# On academia

I am not aligned with any university or company at the moment. If, for whatever reason, you are possessed by some spirit and wish to cite this work, please contact me directly and we can discuss the details. 

# On the naming

OMEN doesn't really mean anything - I just like the way it sounds. At best, it can be considered _an omen of things to come_. ARCHON is from the greek word for `sovereign` / `ruler`, which is 
befitting, I guess. Claude hallucinated a meaning towards OMEN as an acronym (see the PAPER.md, where I just asked Claude to summarize findings in the style of a research paper). 


I hope you find inspirations that may help you move forward with your research in this repository. 
