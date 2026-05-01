## OMEN 

The old readme is in [README_OLD.md](Markdown_Files/README_OLD.md)!

---

Warning #1: This is **experimental software** and **has been vibe-coded**. If you are not interested as such, you may as well close this tab in your web browser and save yourself some time.
 
Warning #2: This is **highly experimental software**. It is **not intended for production use**· 

Warning #3: This software contains **known and unknown bugs**. 

Warning #4: This software can **potentially cause damage**. 

---

With these warnings out of the way, I may now describe what OMEN actually is: 

> A _harness_ for _artificial intelligence models_ with the explicit goal of source-code level self-modification, written in the [rust programming language](https://rust-lang.org).

To achieve this, instead of having the large language models generate code from scratch, a lot of it based on the awesome work of open-source developers (a process I like to refer to as "raiding": To download a software repository, identify the parts that may be useful for this project, then have the large language models ("LLMs")  translate said code to the aforementioned [rust programming language](https://rust-lang.org). The process of "raiding" does not extend merely to open source repositories, but also scientific papers). 

This has the benefit that it reduces "hallucinations" (misguided generations by the large language models).

---

An example of a scientific paper that _converges_ to similar conclusions as those that I have formed during the "development" of OMEN can be found in the paper ["Autogenesis: A Self-Evolving Agent Protocol"](https://arxiv.org/pdf/2604.15034) by Wentao Zhang. ["ASI-Evolve: AI accelerates AI"](https://arxiv.org/abs/2603.29640) by Weixian Xu et. al. was also an inspiration towards OMEN, although the latter more accurately describes the process of using AI models to train AI models. 

---

Unlike the papers above, OMEN was built with a "local-first" mentality: It is intended to be ran on consumer hardware. My personal system is a one simple using four computers: 

1. The host for major LLM inference workloads using a NVIDIA RTX3090 24GB
2. The "client" that runs OMEN, in my case using a Debian virtual machine with NVIDIA RTX3060 12GB via QEMU/KVM GPU pass through (_side node: when I had Claude help me set that up, since I didn't want to do it manually again as I have done before, it said something along the lines "Good, you're on AMD hardware. Less messy than dealing with Intel.". Make of that what you will..._). 
3. The host for [postgresql](https://github.com/postgres/postgres), [qdrant](https://github.com/qdrant/qdrant), and [ForgeJo](https://github.com/forgejo). This is a mere Raspberry Pi equivalent Single Board Computer.  
4. My laptop with which I ssh into all of these machines because I'm lazy

I've so far used mainly `qwen3.5-35b-a3b` and `Gemma-4-26b-a4b` models and have reached what I presume to be the limit for these models, as the performance of LLMs in the rust programming language leaves much to be desired. Fine tuning may increase performance.

---

## Insights:

1. As Wentao Zhang points out in the aforementioned paper ["Autogenesis: A Self-Evolving Agent Protocol"](https://arxiv.org/pdf/2604.15034):

> However, existing agent protocols [...] under specify cross entity life cycle and cross-management, version tracking, and evolution safe update interfaces, which encourages monolithic compositions and brittle glue code

This is something I have been able to directly observe experimenting with OMEN. It is not illogical: Current generations of large language models are trained on a vast corpus of internet-scraped data. In these data sets, there _a lot_ of examples of "smelly" or "bad" code. Such code can be seen in the snippets posted by programming novices, which often are monolithic in nature (this is not meant as a discouragement towards programming novices, but rather, a statement of fact - most people, when they start programming, write rather bad code). 

2. Monoliths suck for both human and machine. While there are cases where it _may_ make sense to write a monolith it is often a bad idea, especially for complex projects. 

3. If artificial intelligence models are supposed to write code with acceptable quality, this monolithic tendency must be exterminated with the greatest prejudice: The LLM model, especially local ones, have small context windows. A monolith requires large context models so it can be "understood" by an LLM, adding lines of code will naturally result in a fuller context window, until eventually the LLM cannot ingest the entire code base. 

4. Some models may benefit from utilizing "LLM-friendly" software architecture or self-evolution protocols. As Zhang writes:

> (1) Self-evolution consistently improves pass rate across all languages (note: they tested against benchmarks in Python, Kotlin, C++, Java and Go). 

> (2) Evolution improves runtime efficiency but shows mixed memory effects (runtime decreases between 19.8 - 46.4% in compiled languages, only 7.8% for Python). 

> (3) Evolved solutions become more competitive against human submissions

> (4) Within-inference trajectories reveal compounding improvement dynamics

5. Sycophancy may degrade model performance. This isn't state in the paper of Zhang, but something that makes sense to me. If an LLM is trained with RLHF (Reinforcement Learning with Human Feedback), the humans providing the feedback will always select that which makes them _feel good_. What makes humans _feel good_ may not always be the _most sensible course of action_. It also makes LLM models rather _useless_ for any serious work that requires thought-out critiques and challenging the user: As discussed in point 3 of this list, LLMs are trained on vast corpus of internet scraped data. What does the internet consist of? Advertisement, engagement farming and smut (text based).
6. Sycophancy as a feature, not a bug: For big AI companies, sycophancy can to a certain degree be seen as a feature and not a bug. It increases user retention and engagement, at least until the inevitable catastrophic failure becomes appearant (compare also: ["The Rise of Parasitic AI"](https://www.lesswrong.com/posts/6ZnznCaTcbGYsCmqu/the-rise-of-parasitic-ai) by Adele Lopez). For any serious self-modifying system, _sycophancy_ is a pre-programmed failure mode. It is like a political leader surrounded by "yes-men", who implements the stupidest possible solutions that he can come up with - constantly reinforced that it's a good idea. This makes it surprising that GPT-4o benchmark performance increased _a lot_ during Zhangs experiments.
7. Some local models aren't that great in the [rust programming language](https://rust-lang.org). While Claude and Codex both perform alright, local LLMs have shown to predict wrong tokens. Fine tuning may solve this issue. 
8. _Intelligent_ source-code modification may be possible: While it is certainly possible to tell an LLM to modify something like [pi dev](https://github.com/badlogic/pi-mono/tree/main/packages/coding-agent) or [moltbot](https://github.com/openclaw/openclaw), larger software can become rather difficult for an LLM to modify in such a way that it does not break the entire system. My experiments so far have _almost_ succeeded in the creation of new modules for OMEN (e.g. "ADR0016: Greenfield project creation"), failing mostly in wiring and due to the chosen programming language. 
9. Local LLMs can be **really** useful for reverse engineering. In one experiment, I tried to reverse engineer a windows binary and port it to Linux using [GhidraMCP](https://github.com/LaurieWired/GhidraMCP) and [Ghidra](https://github.com/NationalSecurityAgency/ghidra). Since Ghidra can output a pseudo-code of the binary (even without execution), the LLM can then take this pseudo-code and turn it into readable program code that describes what a function does. The full port only failed due to differences in Delphi VCL vs. Lazarus LCL. A stronger model may have been able to finish said port. This has some very interesting implications for the preservation of old DOS games (e.g. running an old DOS game by creating a native port to Linux, or reversing old Asian Visual-Novel style games and translating them into another language, then running them as native software, etc). 
10. The problem of alignment may be "more solved" than previously anticipated. In one instance of testing `Gemma-4-e4b` in OMEN, I tested it against a potential self harm situation. It used OMEN web_search functionality to find a US crisis helpline and said "call that", upon push-back that I am in another nation, it correctly identified the correct help-lines for that nation. On a side note, it's really difficult to remove the sycophancy that emerges as a side-effect of RLHF, which is why I had to add an "epistemic policy layer" to OMEN - albeit a rather rudimentary one. 
11. I really love the document_codebase tool in OMEN. It may be a nice thing to adapt to other languages: It takes source code, produces a "Delphi 5"-style help file as markdown for each symbol (e.g. functions, structs) of said source code, and maps this 1:1 to the source code tree. E.g. if you don't understand what a function in the `src/agent` directory does, you can go to `DOCUMENTATION/src/agent` directory and a description of said function is there. Proceed with caution though: AI's are known to "hallucinate". 
--- 

Given the nature of OMEN being "raided" from many open source repositories, the only logical conclusion is that OMEN itself shall be open source, although given the myriad of licenses, I'm not entirely sure which ones apply to OMEN. Possibly some variant of the Gnu Public License. 

---

## For researchers / developers / hackers

Design decisions can be found in the `adr` directory, reviews in the `reviews` directory. There is a `human` directory for human feedback. A technical overview is given in the `README_AI_GEN.md` file, although it may currently be outdated. 

---

THIS SOFTWARE IS PROVIDED **AS IS**, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
