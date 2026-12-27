# Working on vitamin in a cloud thread

For a Claude Code session in the cloud (`CLAUDE_CODE_REMOTE` is `true`) and for any session without the
maintainer's own skills. It takes their place. [CONTRIBUTING.md](../CONTRIBUTING.md) and
[METHOD.md](METHOD.md) hold as well; this page says what to take, in which order to work, and when to stop.

## 1. What a thread takes

One small item that stands alone, named by the maintainer: the parser, the command line, the tools, a message,
a document, or a backlog entry whose cause is in one place.

Look first where the cause is. **Stop before any product code** when the change has to touch one of these:

| Area | For example |
|---|---|
| the order of events: waits, wake-ups, forks, time 0 | `crates/sim-engine/src/sched/`, `exec/` |
| the native back end | `crates/sim-engine/src/native/`, `native_eval/` |
| the value or the type of a constant or a parameter | `crates/elaborate/src/const_*.rs`, `params.rs`, `value/` |
| where a variable is stored, and what two calls share | `crates/elaborate/src/frames_*.rs`, `block_local/`, `class_lower.rs`, `crates/sim-engine/src/state/` |
| a frozen type or `format_version` | [CONTRIBUTING.md](../CONTRIBUTING.md), Frozen types |
| more than 20 files, tests and documents included | |

Count what the change feeds, not only the files it edits. When text that is refused today begins to give a value
in one of these areas (a new cast in a `localparam`, a new form of delay), name for every such place a spelling
that runs today and means exactly the same, its **twin**. Where there is no twin, stop.

To stop is to hand in the design without code: a draft pull request on an empty commit
(`git commit --allow-empty`), its title beginning with `design:`, its text section 2 below. That is a complete
result.

## 2. Before code: the rule and what it rests on

Write this into the pull request's text first.

1. **The rule**, in one sentence: which programs, what they do today, what they will do.
2. **What stays**: the cases the rule leaves as they are, by name.
3. **The premises**: everything the rule takes for granted, one line each, with how it was checked and what
   kind of program would break it.

A premise is checked by looking, never by argument:

- about our code ("only this function writes it"): every place that writes or reads it, from two different
  searches, as `file:line`;
- about the language: the clause of IEEE 1800-2017, by number and in its own words; without the text at hand,
  write `NOT READ` beside the claim, and the maintainer looks it up;
- about behaviour: a small program with its output on `main`'s binary, Icarus Verilog and Verilator.

These questions have broken rules here before. Answer each one:

- Can two calls or two activations of it be alive at the same time?
- Is one statement of the text still one after a loop is unrolled or a body is copied?
- Is an expression evaluated again later, or in another order than its neighbour?
- What happens at time 0, and with a variable that has an initial value?
- Does the clause speak of two operands, or of all of them?
- Does it lean on an order that the standard leaves open, and that the two simulators choose differently?
- Does another defect hide this one today, so that the cure turns a right answer wrong?

Then a second thread tries to break the rule. Give it the pull request, not your conversation. It answers with
programs, not with opinions. When a premise falls, write the rule anew and have it read again; do not add a
condition for the one program that showed it. After the same cause twice, or three rules in a row, stop and
report.

## 3. The bar

Every answer that is right on `main` stays right, and every program that runs on `main` still runs. One lost
program stops the change, however rare it looks. An item that makes illegal text an error loses exactly the
programs that its clause forbids, and no other.

Build `main` beside the branch. Run both, and the two simulators, over programs made for this change, and count
them: the same, newly right, lost. Where the new text has a twin, respell programs that use the twin: both must
print the same. The example of the item is not enough. Vary

- the order of declarations and processes in the text, and one name used in two scopes;
- the place: module, generate block, package, function, static and automatic task, class method;
- the width (1, 32, 33, 64, 65), the sign, 2-state and 4-state, `x` and `z`;
- literal, parameter, overridden parameter, imported constant;
- where time is involved: a clock that starts at 1, divided and gated clocks, `=` and `<=`, `#0`, `fork` with
  each kind of join, two calls at once;
- the back ends (`--backend native`, `vm`, `interp`) and the staged tools (`vcmp`, `velab`, `vrun`).

## 4. The pull request

- One item, one pull request, the gate green. Every change has a test that fails without it. The manual and
  the changelog go with it when a user can see the change.
- Its text holds section 2, the counts of section 3, and a list **Not checked**. The cost in instructions always
  stands in that list: a cloud machine cannot count them.
- Other defects that you meet go into the text, each with a program, not into the change.
- A thread does not merge. The maintainer reviews the pull request, measures its cost and lands it.
