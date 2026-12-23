# What comes first, and who decides

One page for anybody, person or agent, who has to choose between two things while changing vitamin.
What the simulator promises stands in [preview/01-goals-and-scope.md](preview/01-goals-and-scope.md),
how work is done in [METHOD.md](METHOD.md), what is worked on next in [ROADMAP.md](ROADMAP.md).

## Who it is for

Engineers who check a design by simulation and act on what is printed. They do not see a wrong value:
a checker that prints `ok` for one ends the search. A refusal costs them minutes.

## The order of worth

1. **No silent wrong answer.** No program prints a wrong value at exit 0 without a message. This comes
   before features, speed, structure and schedule.
2. **Right answers for ordinary code**, the shapes a normal design or testbench holds, before right
   answers for unusual code.
3. **A refusal that names the construct** and, where there is one, the spelling that works.
4. **The same bytes** on every platform, on every executor and in every run.
5. **Speed**, compile time and memory.
6. **Structure of the source.** It is paid for by the defects it closes or prevents, and the row names them.

## Trade-offs already decided

| The question | The answer |
|---|---|
| A change makes a program that is right or refused today silently wrong | It does not land. |
| A repair lets a program run that a stop used to end, and an older defect shows in it | It lands when the same defect shows today in the same program under other names or in another order, and the backlog names it. When ordinary code meets the older defect, that defect is repaired, or made loud, before the batch reaches `main`. |
| A repair refuses a program that is right today | Only when the same program, renamed or reordered, is refused today for the same reason. Otherwise the owner decides. |
| Two simulators agree against the text of IEEE 1800 | The standard decides; quote the clause. A "shall not" is an error even where the simulators accept it. |
| A design that is right today gets other scope or signal names in its wave file | That is a change of output. It needs a reason and a line in the notes. |
| A change costs more instructions than the gate allows | Compare the compiled functions first. The same code passes; otherwise repair the cause, or the owner decides. |
| An artifact of an older build could be read with another meaning | `format_version` goes up with that change. |
| A root cause is known, and a narrow patch would hide one symptom | Repair the root. |

## Who decides

**The owner:** goals and their order, landing on `main`, what cannot be undone, refusing programs that are
right today, a cost over the bar whose cause is in the release code, paid or new outside services.

**Whoever leads the work** decides the rest, acts, and reports it in one line. That includes: taking a silent
wrong answer found on the way into the batch in progress when ordinary code meets it, raising the format
with the change that needs it, the order in which finished rows land, and deleting what can be built again.

A question goes to the owner once, with a recommendation. Work that does not depend on the answer goes on.
