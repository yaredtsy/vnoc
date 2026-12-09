# 29 · research 02. Methods, and the ideas this design is an instance of

```
methods
├── 0. how this was read
├── 1. the ideas the design is an instance of      and what each gave it
├── 2. the methods used to design and test it
├── 3. prior work on agents working side by side
├── 4. looked at, and not taken
└── 5. context for one task: state, not history
```

## 0. How this was read

Four research passes and five sources brought by hand, in December 2026. How sure each line is, is said with one word:

| Mark | Means |
|---|---|
| **checked** | the source was fetched, and the claim held when a second reader tried to refute it |
| **read** | the source was fetched and read once |
| **lead** | found by a search, from its abstract or a summary. Not read through |
| **memory** | a well-known work, cited from memory. Not fetched |

Every link from a source to this design is an analogy of ours. No source is about a task manager for coding agents. Anything a
build step depends on is checked again in TK0.

## 1. The ideas the design is an instance of

| Idea | Source | What it says | In the design |
|---|---|---|---|
| **hierarchy and near decomposability** | Simon, *The Architecture of Complexity*, 1962 · memory | complex systems are hierarchies whose parts interact strongly inside and weakly between; systems built from stable sub-assemblies survive interruption | the unit: an order inside, a question between ([`../model/00`](../model/00-one-rule.md) §4). Where to put the mark: where the links are fewest. A commit mark where the branch is whole |
| **hierarchical task networks** | HTN planning · memory | a high-level task is broken down by a method into smaller tasks until each can be executed; a step that destroys what another needs is a *threat*, solved by putting one first | draft → split → leaf. A flag's answers *this one first / that one first* |
| **recursive planning with the result put back** | ReCAP, Zhang et al., NeurIPS 2025, arXiv 2510.23822 · read | plan the whole list of subtasks, execute the first, keep the rest; on return, put the child's result beside the parent's plan and revise what is left; keep only the path from the top in the context | a draft is split when work is near; the brief is the path from the top; **what is learned goes up** ([`../model/07`](../model/07-plans-and-tasks.md) §4.5). Its own limit: one agent, and every decision the model's with no outside check, which is what the core adds |
| | ADaPT, Prasad et al., NAACL 2024 · lead | split a subtask further only when the executor fails it | a leaf handed back as too big becomes a draft again ([`../model/08`](../model/08-done-and-wrong.md) §7) |
| | THREAD, Schroeder et al., NAACL 2025 · lead | a child returns only what the parent needs | the same: finish notes, not the whole log |
| **locking at several levels** | Gray, Lorie, Putzolu, Traiger, *Granularity of Locks and Degrees of Consistency*, 1976 · checked | a lock on a record puts an *intention* mark on its file and above; two intention marks are compatible; an intention mark conflicts with a lock on the whole file | **a touch also counts, weakly, on every node above its own** ([`../model/03`](../model/03-needs-flags-experiments.md) §3). With one difference that matters: a lock blocks, a flag warns. The table need not be complete; the merge is the net |
| **operations that commute** | O'Neil, *The Escrow Transactional Method*, 1986 · Shapiro et al., *Conflict-free Replicated Data Types*, 2011 · checked | two updates can run together only if either order gives the same result **and** neither breaks what the other assumed | the role `adds`, and *both, at the merge*. Two routes on the same path are each valid and clash together: that is the merge leaf's check, not something the core can read |
| **a clean merge is not a correct merge** | Apel et al., *Semistructured Merge*, FSE 2011 · Sousa, Dillig, Lahiri, *Verified Three-Way Program Merge*, OOPSLA 2018 · checked | two insertions at one place inside a function have no merge by structure; a text merge can succeed and apply a change twice | **nothing lost, nothing doubled**, checked on the node after every landing ([`../model/03`](../model/03-needs-flags-experiments.md) §4) |
| **a conflict kept as data** | Mimram, Di Giusto, *A Categorical Theory of Patches*, 2013 · checked, by two readers of three | a conflict can be a state that is stored and resolved later, not a failure | a parked flag |
| **reflexion models** | Murphy, Notkin, Sullivan, *Software Reflexion Models*, FSE 1995 · checked | a planned model compared with the code gives three disjoint results: convergence, divergence, absence. An absence is often a stale map (a rename), not missing work | planned and as built: *as planned*, *not in the plan*, *planned, not touched* ([`../model/04`](../model/04-drift-and-as-built.md) §4). Reads are left out of *not touched*; the role is compared, not only the node; a rename is looked for before *not built* is said |
| **optimistic concurrency** | databases · lead | work without locks, and validate when it is brought together | flags are early warnings; the merge leaf and as built are the validation |
| **incremental computation** | Mokhov, Mitchell, Peyton Jones, *Build Systems à la Carte*, 2018 · Hammer et al., *Adapton*, PLDI 2014 · Salsa · leads | recompute only what depends on what changed; stop when a recomputed value is the same; mark dirty at once and recompute when asked | drift is marked lazily and told when a task is taken. Recheck follows the nodes that name the changed one, because declared reads are never all the reads |
| **levels of automation** | Parasuraman, Sheridan, Wickens, 2000 · Horvitz, *Principles of Mixed-Initiative User Interfaces*, 1999 · leads | how much a machine decides is a scale, set for each kind of decision by what a mistake costs and whether it can be undone | the six answers and the settings table ([`../model/05`](../model/05-situations-and-settings.md)). Everything an agent settles is listed and can be opened again |
| | Arora, Vogelsang, Sharma, 2026, a preprint · read | what an agent may decide alone is a requirement, not a detail of a prompt | the same table, written as a policy |
| **interruption at a break** | Iqbal, Bailey, 2005 – 2008 · lead | an interruption costs least between two units of work | an agent is told at its next command; *Your turn* is a list you open, and nothing rings |
| **rolling-wave planning; the 100% rule** | project management · memory | plan in detail only what is near; a split covers its parent | drafts; a split is checked against its draft's scope ([`../model/07`](../model/07-plans-and-tasks.md) §4.1) |
| **aggregates** | domain-driven design (Evans; Vernon) · read, in summary | the group of data whose rules must hold together is written in one write; what crosses groups is computed | a task is that group. The writes that touch several tasks are listed, each all or nothing ([`../model/00`](../model/00-one-rule.md) §8) |
| **goals, assumptions, obstacles** | KAOS (van Lamsweerde, Letier) · read, in summary | say what the system guarantees, what it assumes of others, and how each assumption can fail | [`../agents/05`](../agents/05-going-around.md): nothing depends on the agent using the command |

## 2. The methods used to design and test it

| Method | Source | Used as |
|---|---|---|
| **scenarios with extensions** | use cases (Cockburn); example mapping (Wynne) · memory | a story is the main path; each edge case hangs on one of its events ([`../stories/01`](../stories/01-stories.md) §2) |
| **guide words** | HAZOP; STPA's kinds of unsafe action · memory | the sweep over the events: not done, done twice, too early, too late, in the wrong order, partly, by someone else, stopped half way ([`../stories/01`](../stories/01-stories.md) §8) |
| **generated tests over a state machine** | property-based testing; deterministic simulation · read | generated stories, checked against the rules that always hold ([`../stories/01`](../stories/01-stories.md) §5) |
| **a taxonomy of failures** | Cemri et al., *Why Do Multi-Agent LLM Systems Fail?* (MAST), 2025 · read, in summary | the tagging sheet for trials ([`../stories/01`](../stories/01-stories.md) §7) |
| **one purpose for each concept** | Jackson, *The Essence of Software* · memory | the table of words ([`../model/00`](../model/00-one-rule.md) §9) |
| **decision records** | Nygard, 2011 · memory | the decisions table of the README: one sentence, its reason, where the rest is |

## 3. Prior work on agents working side by side

From one research pass. The numbers are as the pass reported them; the 2026 papers are single preprints.

| Work | What it found | For this design |
|---|---|---|
| Crystal (Brun et al., TSE 2013) · Palantír (Sarma et al., 2003) | warning developers of a conflict before they merge, from trial merges in the background, is practical and wanted | the aim of flags. Trial merges themselves: open question Q8 |
| Cassandra (Kasi, Sarma, 2013) | conflicts between tasks treated as constraints give a task order that avoids them | needs and the order inside a unit |
| CodePlan (Microsoft, 2023) | a repository-wide edit planned from impact analysis | the closest prior work to the ripple |
| AgenticFlict, 2026 | about 28% of 107,000 pull requests by agents conflicted | the problem is real |
| NP-Bench, 2026 | declared disjoint scopes and a merge order took clean integration from 1 of 9 scenarios to 9 of 9; inferring the scope was the weak point | touches, and `lands after`. And the reason as built does not trust the declared scope |
| "Passes Alone, Fails Together", 2026 | telling an agent about the concurrent change recovered most failing runs | both whys in a flag and in the merge leaf's brief |
| CooperBench, 2026 | two agents on one task succeeded about half as often as one | one agent for each unit |
| CAID (Geng, Neubig, 2026) | real worktrees for each agent beat instructions to keep apart; work is handed out when what it depends on is merged | a worktree for each unit. Taking code from a branch that has not landed is a choice you confirm ([`../model/03`](../model/03-needs-flags-experiments.md) §1) |
| Spec Kit, Kiro, OpenSpec | requirements, then design, then tasks, in files | none declares which code a task touches |

## 4. Looked at, and not taken

| What | Why not |
|---|---|
| a full set of UML diagrams, OCL, a formal requirements document | too heavy for one developer and a plan that changes daily. One table of states ([`../model/01`](../model/01-task-and-touch.md) §2) and the rules of `model/00` §8 do the work |
| a formal model in TLA+ or Alloy, before the store is built | generated stories check the same rules with no new tool. Looked at again only if they find ordering bugs they cannot pin down |
| C4 diagrams | one picture of the parts, when a prompt needs it |
| trial merges between open branches | measured first, at the second trial (open question Q8) |
| the top of a file as a node of its own | the weak mark answers the common case (an `adds` on a file does not meet the functions in it). A new kind of address for the rare one is not worth it yet |
| "a read conflicts with an add" | proposed by the locking analogy and refuted when checked. A read of a node another unit adds to is no flag |

## 5. Context for one task: state, not history

For [`../agents/06`](../agents/06-context-and-seams.md). One research pass and two papers brought by hand, December 2026. A
paper marked *read, abstract* was fetched and only its abstract read; a number from it is the paper's own claim. None of these is
about a plan shared by several agents and tied to code: each link is an analogy of ours.

| Work | How read | What it says | For this design |
|---|---|---|---|
| MAGE, Chen et al., EMNLP 2026, arXiv 2606.06090 | read, to its method; results in summary | memory as a tree of the execution; the agent sees the path from the root to where it is: summaries of finished subgoals, the recent steps, hints from branches that failed. A summary is made at a finished subgoal and checked before it is trusted. Reported: 7.8 to 20.4 points more success, 55% fewer tokens; without the check of summaries, 5 to 7 points fewer | the brief is that path. A finish note is the summary at a subgoal's end. **What was tried and failed, as a line for the next reader**, is new here. The check of a finish note is counted first (TK11) |
| StatePlane, Annapureddy et al., arXiv 2603.13644 | read, in part | a position paper, no results: keep state (constraints, commitments, reasons) outside the model, typed as episodes, facts and procedures; rebuild a bounded context for each call; a gate on what is written back; a note is promoted to a fact, then to a procedure | the words *state, not history*. Its promotion is *Keep*: from the task onto the node |
| Context-Folding, Sun et al., arXiv 2510.11967 | read, abstract and project page | an agent branches into a sub-task and returns with a summary; trained for it. Reported: 62.0% against 52.7% for a rolling summary on one benchmark, with an active context ten times smaller | a task that returns a few lines beats a history that is summarised as it grows |
| THREAD, arXiv 2405.17402 · ReCAP, arXiv 2510.23822 | read, abstract | a child returns only what the parent needs; the parent's plan is put back in front of the agent when a child returns | §1 has them: finish notes; what is learned goes up |
| HiAgent, Hu et al., arXiv 2408.09559 | read, abstract | subgoals as chunks of memory: the steps of a finished subgoal are replaced by a summary | the same |
| SWE-grep, Cognition, 2025, a company's post | read | a search model of its own returns files and line ranges; scored for precision first, because a polluted context hurt the worker more than a missing piece | the finder's answer is addresses, and few of them |
| FastContext, arXiv 2606.14066, withdrawn by its authors | read, abstract | a search sub-agent that returns paths and line ranges. Reported: up to 5.5% more tasks solved, up to 60% fewer tokens | the same; a withdrawn preprint, so a lead and no more |
| Anthropic: the multi-agent research system; context engineering; advanced tool use, 2025, posts | read | a sub-agent needs an objective, the form of its answer and its limits, or searches are done twice; what is large is passed as a reference to a stored thing, not retold; identifiers first and the content when asked. Reported: about 15 times the tokens of one agent; loading tool descriptions on demand cut tokens by 85% and raised accuracy. The same post: looking things up while working is slower than having them, and a mix is advised | zoom, with the sure things given at once; the finder's answer has a fixed form and is kept on the leaf; a task waits behind a path, not a retelling |
| Cognition, *Don't Build Multi-Agents*, 2025, a post | read | **against:** a context split between agents loses the decisions that were made on the way; a sub-agent should answer questions and not write code | the finder only answers. And the risk of a new session for every step: the finish note must carry the decisions, not only what changed |
| *Towards a Science of Scaling Agent Systems*, arXiv 2512.08296 | read, in part | **against:** on work that is a sequence, every set-up of several agents did worse than one (39% to 70%); with one checker in the middle, errors spread far less than between independent agents | one agent for one unit stays. A new session for each step is a thing to measure, not to assume |
| TalkHier, arXiv 2502.11098 | read | a message between agents with fixed fields (the message, the background, the work so far) did better than one without the background: 87% against 78% | the path: a hand-over with its background, in a fixed form |
| *Voting or Consensus?*, arXiv 2502.19130 | read, abstract | more rounds of discussion before a decision lowered the result | agents that talk first get two turns at most, and whether they should talk at all is tested |
| HiL-Bench, arXiv 2604.09408 | read, abstract | agents are poor at knowing when they miss something and should ask | what a leaf surely needs is in its brief; zoom is for the rest |
| MAST, arXiv 2503.13657 | read, abstract | fourteen kinds of failure of systems of several agents | §2 has it: the tagging sheet |

Not found: any study of a question going up one level at a time against straight to the top; of a worker that searches again
after a finder answered; of what a task should be told about a finished task beside it. Those three are ours to measure.

Back: [`../README.md`](../README.md)
