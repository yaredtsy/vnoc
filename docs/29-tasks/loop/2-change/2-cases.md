# 29 · loop 2.2. Seven cases, counted

Miniblog: the top task, three features under it, each with two or three parts, about forty tasks in all. One session works,
unless the case says otherwise. For each case: what is written, who is asked, and how many readings it costs. A *reading* is one answer to
one copy of a message: someone looked at one task with the message in front of it.

```
 ▣ Miniblog
 ├ ◇ add post         ◐
 │   └ the store      ◐  1.1 + Post  done · 1.3 + get_post  in hand
 ├ ◇ add comment      ◐                                  needs add post
 │   ├ the model      ✓  2.1 + Comment  done · 2.2 + save_comment  done
 │   └ the api        ◌  2.3 + add_comment  todo · 2.4 + clean_text  todo
 └ ◇ add follows      ◌  a draft
```

## 1. A typo

You fix "recieve" in Miniblog's description, with `--quiet`.

| Written | one note on Miniblog, the one `edit` always writes |
|---|---|
| **Asked** | nobody |
| **Readings** | **0** |

## 2. A change under *add post* that *add comment* depends on

The agent, working `1.3 + get_post`, finds that a post's id must be a text (a uuid). It says so, and passes it to the task
that depends on *add post*:

```bash
vnoc task note "a post's id is a text (a uuid), not a number: get_post takes a str" --to 2
```

| Written | the note on `1.3`, and a **new** copy on *add comment* |
|---|---|
| **now** | nobody is asked. The agent goes on with `1.3` |
| **when a task under *add comment* is next taken** | the brief opens with FOR YOU: the copy on *add comment*. The agent reads the level (two lines: *the model*, *the api*) and answers: kept, `--to "the model" --say "Comment.post_id follows"`. *the api* only passes the id through: not passed |
| ***the model*** | its copy is answered: kept, `--to 2.1`. `2.2 + save_comment` saves what it is given: not passed |
| **`2.1 + Comment`** | it is finished, so its copy goes to you, in *Your turn*: *a message reached finished work*. You reopen it for a round |
| **Readings** | **3**, of forty tasks: add comment · the model · 2.1. Never asked: *the api* and its two leaves, `2.2`, *add follows* and everything it will have |

The message was passed to *add comment*, not to its leaves, because that is where the dependency is: one decision there
spared four tasks the question. The agent could also have read the outline and named `2.1` itself: one reading, and its own
judgement for the whole of *add comment*. Both are the same records.

## 3. You change the top

You add to Miniblog: "a comment has an author". The answer of `edit` says where it could go: three children. You pass it to
one: `--to 2`.

| Written | the edit's note on Miniblog; a new copy on *add comment* |
|---|---|
| **add comment** | when something under it is next taken: kept, passed to *the model*. The agent also adds a leaf there (`2.5`, the author on `Comment`): an ordinary `add`, approved as the settings say |
| **add post · add follows** | never told |
| **Readings** | **2** and one new leaf. Had you passed it to all three, two would have answered *not mine*, once each, and nothing under them would have been asked: **4** |

Nobody is working when you make the change? Then nothing happens that day. The readings come one by one, as tasks are taken.
A branch that is dropped before anyone takes it never reads its messages.

## 4. A leaf finds a case the plan did not think of

The agent, on `2.3 + add_comment`: what if the post was deleted between the page and the click? The plan does not say.

```bash
vnoc task note "a comment on a post that was deleted: 404 or 410? the plan does not say" --up
```

| Written | the note on `2.3`; a new copy on *the api* |
|---|---|
| **`2.3`** | not blocked: it writes what the plan says and goes on. If it could not, it would hand the leaf back, or ask you |
| ***the api*** | read when anything under it is next taken (`2.4`, some minutes later). Its answer: kept, and an edit of *the api*'s description (*404, as for a post that never was*), or one more leaf. Or passed up again, when it is not *the api*'s to decide |
| **Readings** | **1** |

Nobody else holds *the api*, so the agent could also have edited it at once, as the settings allow. Passing it up is the
way that leaves the decision to whoever next looks at that level, and it is the only way when another session holds it.

## 5. The session is lost in the middle

In case 2, the usage limit ends the session right after the note. No hook runs at that moment.

| In the store | the note on `1.3`; the copy on *add comment*, new. `1.3` is still in hand, under that session's name |
|---|---|
| **on disk** | the code as it was written, committed or not |
| **lost** | what the agent was thinking since its last note |
| **the next session** | is told at its start: *1.3 is held by a session that did not end; it last moved 12 min ago: `vnoc task take k8c2 --over` goes on with it*. It takes it, and the brief says: *look at what is written before you write*. The copy on *add comment* waits there, as in case 2 |
| **Readings** | the same **3**, later |

## 6. The task is in hand by another session

Two sessions, in two worktrees. A works under *add post*; B holds `2.3 + add_comment`. A passes the note of case 2 to `2.3`
as well, because `2.3` calls `get_post`.

| Written | the note; a new copy on `2.3` |
|---|---|
| **B** | is not stopped. At its next prompt, one line: *for 2.3, from 1.3 + get_post: a post's id is a text now · `vnoc task thread e6`*. B answers: kept, and changes what it is writing |
| **A** | does not edit `2.3`: a task in hand by another session is passed a message, never rewritten |
| **Readings** | **1** |

## 7. A *not mine* that was wrong

In case 3, had the message also gone to *the api*, the agent might have said *not mine*. It was wrong: `add_comment` must
store the author.

| What catches it | |
|---|---|
| the check of the task above, when it closes | a test of the feature fails |
| you | every answer an agent gave is listed with its line of why. You pass the message again, to that task |
| the next message | nothing: a wrong *not mine* is not found by a later change. So the two above matter |

It costs what a wrong plan costs anywhere: a round on a leaf. The design does not prevent it; it makes it visible and cheap to
reverse. How often agents say *not mine* wrongly, and how often a message is never passed to a task that needed it, are two
numbers to measure ([`../4-measure/2-report-and-benchmark.md`](../4-measure/2-report-and-benchmark.md) §3).

## What the seven show

| Case | Written | Readings |
|---|---|---|
| a typo | one note | 0 |
| a change another feature depends on | one note, copies on one path | 3 of forty |
| a change at the top | one note, one copy | 2; nothing until a task is taken |
| a leaf finds a case | one note, one copy above | 1 |
| a lost session | nothing more | the same, later |
| a task in hand by another session | one copy | 1, at its holder's next prompt |
| a wrong answer | nothing more | one round on one leaf, when it is seen |

Next: [`../3-agent/1-verbs-and-output.md`](../3-agent/1-verbs-and-output.md)
