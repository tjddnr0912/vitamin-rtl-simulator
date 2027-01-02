# Changelog

All notable changes to **vitamin** are recorded here. The format loosely follows
[Keep a Changelog](https://keepachangelog.com/); dates are ISO-8601.

Per-slice engineering detail lives in [docs/history/ROADMAP_ARCHIVE.md](docs/history/ROADMAP_ARCHIVE.md)
(§4.5.x); the sections below summarise what
changed for a user of the simulator.

## [Unreleased]

### Fixed — a function reads the names of the scope that declares it

- A function of a module, an interface or a generate block that is copied into its caller, and a
  constant call of a module's function, now take a name they do not declare, and the ranges of their
  formals, result and locals, from the scope that declares the function (IEEE 1800-2017 23.9). The
  default of an argument that a call leaves out is read there too (13.5.3). A generate block, a loop's
  genvar or a named block around the call that declares the same name answered before.

  With `parameter W = 4, K = 3;` in the module and `localparam W = 9; localparam K = 100;` in a
  generate block `g`, called inside `g`:

  | call | function | printed before | printed now |
  |---|---|---|---|
  | `f(-1)`, `$bits(f(-1))` | `function [W-1:0] f(input int a); f = a;` | `1ff`, 9 | `f`, 4 |
  | `h(-1)` | `function [15:0] h(input [W-1:0] a); h = a;` | `01ff` | `000f` |
  | `b(1)` | `function [15:0] b(input int a); b = a + K;` | `101` | `4` |
  | `l(-1)` | a local `reg [W-1:0] t` between `a` and the result | `01ff` | `000f` |

  A program that ran on one of those wrong values may be refused now: a bit select of a formal or a
  local in a constant function, which had an answer only because a genvar or a constant of the caller
  had the same name, is refused like the same program with the names told apart.

### Fixed — a field width on `%h`, `%x`, `%o` and `%b`

- A field width on `%h`, `%x`, `%o` or `%b` now sizes the digits (IEEE 1800-2017 21.2.1.3): the
  value is printed without its leading zeros, filled on the left with zeros up to the width, and
  never cut. Every digit of the type was printed before, and a wider field was filled with blanks
  (`%6h`) or zeros (`%06h`).

  | format | value | printed before | printed now |
  |---|---|---|---|
  | `%3h` | 32-bit 5 | `00000005` | `005` |
  | `%6h` | 8-bit 5 | four blanks, then `05` | `000005` |
  | `%02h` | 32-bit 5 | `00000005` | `05` |
  | `%08h` | 64-bit `'h1234` | `0000000000001234` | `00001234` |

  This holds for every task and function that formats, and for the elaboration messages. Text
  made this way and compared with `==`, or written to a file, changes too. Icarus Verilog prints
  the old form. `%h` with no width, `%0h`, `%d` and the `-` flag print as before.
- A field that is full leaves no blank before it any more: `$fwrite(fd, "%3h%3h", a, b)` writes
  `005006` for 5 and 6, which `$fscanf(fd, "%h%h", ..)` reads as one number. A blank or a comma
  between the formats keeps the fields apart.

### Fixed — `$countbits` is a signed `int`

- `$countbits` returns an `int` (IEEE 1800-2017 20.9). It was an unsigned 32-bit value and made
  the expression around it unsigned, silently: `if ($countbits(v, 1'b1) - 9 < 0)` was never true,
  `$countbits(v, 1'b1) - 9` printed 4294967291 for -5, and a division, a `>>>`, a `case` and a
  widening assignment went the same way. `%d` of a count is 11 characters wide now, as for every
  `int`; it was 10.
- `$countbits` has a value in a parameter with a declared type and in a generate condition, as
  `$countones` has. It was refused. An x or z bit in the value or in a control bit is still
  refused there.

### Fixed — a string inside a concatenation, a replication, a `?:` or a `let` keeps its letters

- A concatenation or replication with a string operand, and a `?:` with a string arm, is a string
  for everything that reads it, at any depth, also through a `let`, a method, an element, a call or
  a cast (IEEE 1800-2017 11.4.12.2, 11.4.11, 6.16). A nested part was packed at 8 bits a string,
  silently: with `a` = "ab" and `b` = "wxyz", `$display("%s", {"[",{a,"-",b},"]"})` printed `yz]`,
  and now prints `[ab-wxyz]`. A comparison, a `case`, a character select, a method, a cast and
  `$bits` read such a value as a string too.
- A replicated string operand is evaluated once, also for a count of zero (11.4.12.1):
  `{3{f()}}` called `f` three times and `{0{f()}}` not at all, and each now calls it once.
- `string'("text")`, and a literal bound to a `string` formal or local of a function, are strings
  (6.16): a zero byte of such a literal is not one of its characters.
- Under an x condition a `?:` of two strings gives the string if they are equal, else the empty
  one (11.4.11).
- `$bits` of a string or of a string expression is 8 for each character it has now (20.6.2). It
  was refused, or 1 for an element or a formal.
- A replication of count zero as an operand of a concatenation that is assigned to a string is
  accepted (11.4.12.1): `s = {a, {0{8'h41}}};` was refused.
- Now refused, though they ran: `$bits` of a string expression with a call, a method or a
  `$sformatf` anywhere inside (20.6.2); `%u` and `%z` of a string `?:` or a string formal
  (21.2.1.2); a real, or a `%u` of a string, in a string replication of count zero (11.4.12); a
  function that writes a module variable, called in a string replication of count zero inside an
  argument of `delete` on an associative array; a string replication count that is negative at its
  own width, `{(4'sd7+4'sd1){s}}` (11.4.12.1); more than 67,108,864 (2^26) copies of a string.

### Fixed — a comment in a memory file

- In a file read by `$readmemh` or `$readmemb`, into a fixed memory or an associative array, a
  comment is white space: it separates two numbers, it may hold any byte, and a block comment ends
  at the first `*/` behind its `/*` (IEEE 1800-2017 21.4, 5.4). A block comment left nothing
  between the numbers, silently: the file `11/*a*/22` / `33/*b*/44` loaded `22 44` into the first
  two words of a four-word memory and left the other two, and now loads `11 22 33 44`. A comment
  with a byte that is not UTF-8 (a Latin-1 `©`) loaded nothing, with "unable to open".
- `/*/` no longer counts as a whole comment, and one form now loads fewer words: `11 22 /*/ 33 44`
  loaded `11 22 33 44`, and now loads `11 22` and warns that there are not enough words.
- A stray character such as `,` that only a block comment parts from its number is now a word of
  its own, and it loads as 0: `11/*a*/, 22` loaded `11 22`, and now loads `11 00 22`.
- A file with many comments loads much faster: of 65,536 words with a comment behind each, the
  retired instructions of the run went from about 187 G (line comments) and 310 G (block comments)
  to about 0.37 G each. Without comments they are about 1.5 % more.

### Fixed — a variable of a loop's block starts anew at each entry of the block

- In an automatic task or function, a class method, and for an `automatic` variable of a block in a
  static task or function, a variable that a block inside a loop declares without an initial value
  takes the default of its type each time control enters the block (IEEE 1800-2017 6.21). It kept
  the value of the last turn, silently. Changed results: `for (int i = 0; i < 2; i++) begin int c;
  for (int j = 0; j < 4; j++) if (v[i*4+j]) c++; ones += c * (i + 1); end`, called with `8'hff` and
  `8'h37`, printed `20` and `13`, and now prints `12` and `7`.
- A class method with such a variable was refused (E3010) and now runs ; it stays refused where a
  block inside the loop declares a variable of the same name.
- An `automatic` string of a static task or `function void` that only a method of its own writes
  (`s.itoa(..)`) is started anew too.
- A routine in which a `join_any` or `join_none` process names a variable of a looped block stays as
  it was.

### Fixed — a foreach index named st

- `foreach (a[st])`, and `st0`, `st1`, .. in a loop over several indices, had a wrong value or no
  end in a function or an automatic task, and was E3009 in a process or in a static task that a
  process calls. In a wave file the loop's own second variable `__foreach_st_<n>` is now
  `__foreach_st_<n>_`.

### Added — a cast to an enum type, `e_t'(expr)`

- A cast to an enum of any base type runs (IEEE 1800-2017 6.24.1): a module's own enum, one imported
  by name or by wildcard, `pkg::e_t'(…)`, and as a constant, a range bound or a parameter override.
  `enum {…}` and every keyword base were E3009 (E2002 as an override).
- A constant expression over a cast to an enum with a keyword base (`enum {…}`, `enum byte {…}`) has
  the value, width and sign IEEE 1800-2017 11.6 and 11.8 give it, and an untyped parameter over one
  has its type. Refused as before (E3009, E3010) over such a cast: an operator whose result leaves its
  own width where the place states no width (an enum label, a parameter override), an operand whose
  type is only inferred, nests of eleven levels or more, and a constant call beside the cast in a
  design where a block variable of some routine hides another name of that routine.
- A design that evaluates no cast to an enum with a keyword base, in its statements and ranges either,
  answers as before: one stands in a module without an instance, in a generate branch or in the arm of a
  constant `?:` that is not taken. Such an arm gives the constant no type: over `localparam byte KB = -3;`,
  `localparam int P = 1 ? KB : u_t'(5);` with `enum int unsigned` stays -3 (it is 253). The bound of a
  range has its type where no parameter, override or generate construct of the source holds such a
  cast: `logic [(1 ? KB : u_t'(5)) - 250:0] v` had 254 bits and has 4. And
  `parameter real P = e_t'(3)` under `#(.P(5))` stays an integer: `P / 2` is 2.0 (it is 2.5).
- A label of a generate `case` that is one was passed over without a message. The expressions of such a
  `case` are compared at the longest of their sizes, signed if all are (12.5). Nothing else changes in a
  design that ran.
- In any other design (it was refused) whose constant text holds one, a constant has the type of its
  text: both arms of a `?:`, and a stated `signed` or `unsigned`. Every generate `case` there is compared
  by 12.5.
- As in Verilator the base of a `**` in such a `case` keeps its own sign, and so do `/` and `%` in an
  expression whose operands all have the longest size already. These have no size here: a string
  parameter, a real operand, `$unsigned('0)`, a constant or an override that is an unsized fill or a cast
  of a real, a number above 32 bits that is longer than all the others, and a call in a design where a
  block variable of some routine hides another name of that routine. A `case` without such a cast beside
  one of these compares by number, as before. One with such a cast is refused (E3009), and the message
  names what has no size; in a design that ran before, the label with the cast is still passed over.
- A `real` parameter whose default is a cast to an enum is a real there: `parameter real P = e_t'(3)`. `%h`,
  `%b` and `%o` of it are refused as of any other real.
- Refused as before over a cast to any enum: x or z in the constant of a 4-state enum, a constant
  call of a function with the cast in a statement, and a real operand. A cast to an enum over a
  64-bit vector (`enum bit [63:0]`) is refused where one to `logic [63:0]` is: as an untyped
  parameter, a range bound and the expression of a generate `case`. As a label there it is passed
  over without a message, as that one is.

### Fixed — constant operators and overrides

- A unary plus in a constant extends its operand by the sign of the expression:
  `localparam logic [71:0] P = +4'sd9;` was `00fffffffffffffff9`, and `+4'b1x01` there was refused.
  A plus alone over a parameter whose override states no type (`#(.P(N + 1))`) is as before in a
  declaration above 64 bits.
- A `real` parameter takes an integral constant of more than 64 bits (`#(.R({64'd3, 8'h5A}))`),
  `$signed(8'd200)`, and one with x or z digits, which count as 0; they were E3009.
- `$clog2` of a negative real is that of the 32-bit integer it converts to, 32 for -5.0; it was x. In a
  constant it stays refused.

### Fixed — casts to a typedef

- A cast to an `enum bit [N]` reads x and z as 0; it kept them.

### Added — `integer unsigned` function results, `priority0` as a name, `b` as a UDP state

- `function integer unsigned f(…)` and `function integer signed f(…)` (IEEE 1800-2017 A.2.2.1, A.2.6)
  are read; they were E2002. The result is 32 bits, 4-state, unsigned or signed as written.
- `priority0` is an identifier (it is not in IEEE 1800-2017 Table B.1); it was a reserved word, E2002.
  vita's non-standard qualifier `priority0 if` / `priority0 case` still works.
- `b` (0 or 1) in the current-state field of a sequential UDP (IEEE 1800-2017 Table 29-1). It was
  E2002.

### Fixed — `--hier-tree` and `--inst-paths` on a staged applet

- `vcmp`, `velab` and `vrun` refuse `--hier-tree` and `--inst-paths` with exit 3, as they refuse
  `--obs-dir` and `--probe`. They accepted both, wrote no file and exited 0. One-shot `vita` writes
  them as before.

### Added — `q = {};` and `foreach (pkg::A[k])`

- `{}`, the empty unpacked array concatenation (IEEE 1800-2017 7.10.4, 10.10), is read as `'{}`: it
  empties a queue or a dynamic array in an assignment or a declaration, and is the empty actual of an
  `input` dynamic-array formal. It was E2002. Everywhere else it is refused, now mostly as E3009.
- An assignment pattern as a range bound or a dimension (`logic ['{1}:0] v;`, `int a ['{}];`) is
  E3009, in both spellings of the empty one. `v` was silently one bit wide and `a` had 32 elements.
- `foreach (pkg::A[k])` and `foreach (pkg::A[i,j])` walk a fixed-size unpacked array of a package
  without an import (IEEE 1800-2017 12.7.3, A.6.8). It was E2002.

### Added — an array method with a `with` clause and no parentheses

- `r = q.find with (item > 2);` and `s = q.sum with (item + 1);` are read as `q.find() with (…)` and
  `q.sum() with (…)` (IEEE 1800-2017 7.12, A.8.2), for every locator and reduction method. They were
  E2002. What is refused with the parentheses is refused without them, and `q.sort with (…)` stays
  E2002 in both spellings.

### Fixed — a packed array of a packed struct as a package struct's member

- Inside a package, `elem_t [N-1:0] m` as a member of a named packed struct now composes, with one
  `[hi:0]` dimension and an element named bare in its own package or as `pkg::name`, by its own
  declaration (not a typedef alias of it): a packed struct with no sign keyword whose members are
  `logic` or `logic [N:0]` (one descending dimension, LSB 0, or none), the bare name of a
  `typedef logic [D:0]` of the same package (D a decimal literal) that no packed struct or union
  in `$unit` or a wildcard-imported package also names, or, one level down, a `struct packed`
  with no sign keyword of one or more such `logic` members, anonymous or named bare in the same
  package; each type declared at the top of the package, its name not escaped: every OpenTitan
  `*_reg_pkg` multireg member. So do a typedef alias of that element, a parameter of the alias
  and an ANSI port `pkg::alias p` with no dimension or default after its name; and, for such a
  `typedef logic [D:0]` `v_t`, a function return and a function or task ANSI formal written
  `input` of type `v_t [l:r]`, `l` and `r` integer literals. They were E2002. `s.m[2].q` reads and writes as the flat part-select,
  and `s.m[2]` reads as one; a whole-element write `s.m[2] = …` of an element wider than one bit
  is E2002, as on the keyword member. `s.m[i].q` reads and writes with `i` an `int` or
  `int unsigned` `for` variable in `always_comb` or a genvar in a continuous assign. A run-time
  index out of the dimension reads `x` and writes nothing; a literal index out of it is E2002.
- Kept loud: every other member, alias, return or formal form (an enum member, a signed struct or
  a struct two levels down in the element among them, and an element, member type or base reached
  through an import, a chained alias, `$unit`, an escaped name or a subroutine body), an index or an assignment form past that
  rule, and a pattern onto such a struct. Each is E2002 and names the form, except a pattern the
  parser does not see as the whole right-hand side of a declaration or an assignment (a function
  argument or return, a cast, a comparison, a port actual), which is E3009 with the text it has on
  the keyword member. No declaration, select or byte of a design that already compiled moves.

### Changed — a constant that divides by a wrapped zero is E3009

- A parameter or a declaration range bound whose value divides by zero at the expression's width
  is refused (`E3009`) instead of taking a value. `16'd1 % ('1 + 1'b1)` divides by the 32-bit sum
  `'1 + 1'b1`, which is 0, so it is `x` (IEEE 1800-2017 §11.4.3); vita folded the divisor at
  unlimited width and answered `1 % 2^32`: `localparam logic [31:0] C = (16'd1 % ('1 + 1'b1)) + 1;`
  was 2 and `logic [((16'd1 % ('1 + 1'b1)) + 1):0] d;` was 3 bits (Icarus Verilog and Verilator:
  `x`; an `x` range bound is illegal, §6.9.1). The same holds for `/`, for `0 ** -k` with a base
  that is 0 at its width (Table 11-4), and for every parameter binder (module, generate block,
  instance, package) and the four declaration-bound sinks (a packed dimension, a parameter's
  declared range and the two unpacked-dimension sinks). The message names the operand and its
  width: "the divisor of the `%` (the `+` operation) is 0 in its 32-bit context, so the `%` is `x`".
  The origin named is the one whose `x` reaches the result (not one absorbed, shifted out or
  truncated away beside it, and the taken arm's under a known `?:` condition). Each operator keeps
  one origin, the left operand's while it owns a surviving `x` bit there, else the right's; when a
  later operator or truncation removes that origin's bits the message says "an operation in it is
  `x`" without naming one, even where the other operand's `x` survives. An `x` range bound is refused
  even where an earlier instance of the same declaration took the one-bit default.
- Kept, as before: an `x` that an operator absorbs (`& 32'd0`, `| '1`, a shift that moves every
  `x` bit out, the untaken arm of a known condition) keeps its value; a parameter whose
  value has 0 under every `x` bit (`localparam int L = 16'd0 % ('1 + 1'b1);` is 0, IEEE's 2-state
  value; a `logic` parameter of that shape reads `x` in Icarus Verilog and still binds 0); an
  expression that names a real parameter or holds a real literal; an override, an enum label and
  a generate-case scrutinee (each still takes the unlimited fold first); a parameter wider than 64 bits.

### Fixed — text output keeps its bytes

- A byte at or above 0x80 in RTL text reaches stdout, the `--log` file, files and MCD / STDOUT /
  STDERR descriptors, string variables and severity messages unchanged. It was replaced by U+FFFD
  (`ef bf bd`) or re-encoded as a two-byte UTF-8 sequence (`%c` of `8'hC8` printed `c3 88`). This
  covers string literals, string variables, packed values (`%s`, `%c`), `%p`, `$timeformat`
  suffixes, `$sformatf` / `$sformat` / `$swrite` and concatenation, `$strobe` / `$monitor`,
  `$info` / `$warning` / `$error` / `$fatal` (at run time, inside functions and tasks, in
  deferred assertions and at elaboration) and `$sscanf` / `$fscanf` format literals, on every
  backend and in the staged flow. `{s, "!"}` of `string'(16'hC841)` is `c8 41 21`, and
  `$error("%s", s)` prints `c8 41`, as Icarus Verilog, sv2v and Verilator do.
- A `%s` / `%c` / `%p` / `%m` field width and a `$timeformat` minimum width count bytes (IEEE
  1800-2017 §21.2.1.8: a string is 8 bits per character), so `%5s` of `"é"` (two bytes) pads
  three spaces, as Icarus Verilog, sv2v and Verilator do; it padded four.
- `$test$plusargs` / `$value$plusargs` compare their query as bytes: a query that ends inside a
  UTF-8 character matches the argument's bytes, and a query holding a byte above 0x7f no longer
  matches an argument that spells U+FFFD.
- File names (`$fopen`, `$readmem*`, `$dumpfile`), `$vita_stage` labels and the command line are
  converted as before (see the limitations page).

### Changed — `%u` / `%z` of an argument with no binary form are E3009 (were consumed silently)

- `%u` / `%U` / `%z` / `%Z` of a `real`, a `string` or a class handle, and of a call to a function
  declared to return `string` or declared without a return range, are refused (`E3009`) under a
  literal format: IEEE 1800-2017 §21.2.1.2 takes an integral argument only. A one-bit function
  declared without a range (`function f(input x)`, `function logic f`) is refused too, because
  vita records a class-typed return in the same shape. Every other `%u` / `%z` still emits no text.
- A `$fscanf` / `$sscanf` format whose `%u` / `%z` (the binary read, §21.3.4.3) the scan can reach
  is refused (`E3009`); the scan stopped there and read nothing. A `$sscanf` suppressed read
  (`%*u` / `%*z`) after an assigning conversion, with nothing assigned after it, is not refused:
  vita gives the count and values the format before the `%*u` gives. It stays refused when the
  format before it has no assigning conversion (`%*d%*u`: a -1 / 0 question at the end of the
  input), and an unsuppressed zero-width conversion after it (`%0d`) is refused by design.

### Fixed — a delayed continuous assignment decides on the value its target will hold

- `assign #d lhs = rhs;` (and `#(rise, fall[, turnoff])`, a runtime delay, a net-declaration
  delay, `#0`) compares and times a change on the value the left-hand side stores, as IEEE 1800
  §10.3.3 describes, not on the right-hand side. A right-hand side wider than its target
  rescheduled on bits the target drops: `wire [3:0] y; assign #4 y = a8;` with `a8` going 1 then
  17 inside the delay landed `y = 1` six units after the first change instead of four, and
  `assign #(4,1) v = y + 1;` took the rising delay for 15 + 1 (Icarus Verilog, sv2v and
  Verilator agree on the earlier times). The same held for a `real` rounded into a part-select,
  a concatenation or an integer, and for an `x` or `z` bit arriving at a 2-state target, which
  stores 0: `int y; assign #(1,4) y = a;` with `a` going from 5 to `4'bx` is a fall to 0 (t+4),
  where it took the x delay (t+1; Icarus Verilog t+4).
- A `real` target compares real values: `-0.0` arriving where `+0.0` is scheduled or held
  changes nothing (it reached the net as `-0.0`), and a new value equal to the one the target
  holds cancels a pending change, at time 0 and on a word of a `real` array too, at the
  constant indices a continuous assignment to such an array accepts: an unsized literal, a
  parameter, `+` / `-` of those (`ra[P-1]`, `ra[1-1]`), in an ascending or descending range
  (`ra[1]` of `real ra[1:2]`, `real ra[5:4]`), in a generate scope too. Other constant
  spellings — a sized literal (`ra[1'b1]`, `ra[64'd1]`), `$clog2`, `?:`, a cast, a constant
  function call — and an array with a negative bound (`real ra[-1:0]`) are refused there
  (`VITA-E3018`), as before (queued). Its rise / fall
  delay is chosen by the value — nonzero to zero falls, anything else rises — where it was
  chosen per bit of the IEEE pattern (`1.0` to `2.0` fell); an integral right-hand side is
  converted first (`int` 3 to 5 rises). A right-hand side going to `z` stores `0.0` and takes
  the fall delay (no simulator decides it: recorded).
- An `assign #0` copy keeps its own time-0 decision: the time-0 copy repair re-wrote it, so
  `c` read `-0.0` where Icarus Verilog and sv2v read `+0.0`.
- A continuous assignment to an element of a dynamic array, which IEEE 1800 §6.21 forbids and
  vitamin still runs (queued for a refusal), keeps deciding on its right-hand side as before.

### Changed — what `always_comb` and `@*` wait on follows the IEEE lists

- An `always_comb` / `always_latch` (and a module-item deferred assertion, which is one) waits on
  every variable read in it or in a function it calls (IEEE 1800-2017 §9.2.2.2.1). A
  `function void` it calls now counts — automatic or static, and a function called through an
  output formal, one that writes a module variable, one called in an lvalue index, one called
  inside another function's body: each one's reads were missed, so the block ran once and kept a
  stale value where Icarus Verilog, sv2v and Verilator re-run it. A task adds only its
  arguments: a static task's body reads used to wake the block, and two `always_comb` calling
  one static task through its shared formal (or one static `function void`) no longer loop to
  `F-RUN-NO-CONVERGE`.
- A read covered by what the block itself writes is left out (exception b), per variable and by
  constant select: the generate-loop pair `any[k] = '0; any[k] |= m[k];` per iteration no longer
  loops to `F-RUN-NO-CONVERGE`: VeeR EH1's `lsu_bus_buffer` and EL2's `ifu_ic_mem` now run as
  written (measured with only that local workaround reverted: `TEST_PASSED`, the same cycle counts).
  A write through a variable index covers nothing.
- An assertion's action block adds nothing to an `always_comb` (its condition does), as
  §9.2.2.2.1 says; Icarus Verilog and Verilator re-run the block on an action-only read. A read
  covered only by a write inside a called function is left out too, as the same clause says; all
  three tools re-run there. A nonblocking write covers like a blocking one (`v <= a; y = v;` does
  not re-run on the update of `v`; Icarus Verilog agrees, sv2v and Verilator re-run).
- A `ref` or `const ref` argument is a read of the block, not a write: a `const ref` actual never
  covers, and a `ref` actual covers exactly the bits the subroutine writes of it, as the same write
  spelled in the block would (`t(g)` whose task writes `x[1]` covers `g[1]`, not the rest of `g`);
  it was treated as an `inout` copy-out, so `always_comb y = f(g);` with `f(const ref logic x)`
  never re-ran on `g`.
- A system task or function output argument is a write of the block (§9.2.2.2.1 exception b):
  `$sscanf(s, "%d", g)`, `$cast(g, e)`, `$value$plusargs("N=%d", g)`, `$sformat(g, ..)`, a
  `$random(g)` seed, `$readmemh(.., m)`, `aa.first(k)` in an `always_comb` no longer wake it on
  `g` / `m` / `k`; Verilator agrees where it runs them, Icarus Verilog reads the destination.
  `always @*` still reads it.
- Through a hierarchical path the block waits on what its local twin waits on: a hierarchical
  task's unpacked-array argument in a static task called from `always_comb`, a hierarchical fill
  (`u.v = '1`), `$readmemh` into a hierarchical associative array, `$bits(u.x)` in a select
  (they woke the block on reads inside the task or the select that were not the block's).
- An `always @*` / `@(*)` waits on the identifiers of its statement (§9.4.2.2): a call's
  arguments, not the body of the static function, `function void` or task it inlines (an argument
  the body ignores still counts), and not the variable a compound assignment (`v[k] |= m`,
  `n++`) writes. An `@(*)` inside a static, non-recursive task body waits on its own statement
  (it waited on nothing, `VITA-W3056 ... it can never wake`, or never woke), and only on that
  statement, not on the statements after it (those were added when the design also had a
  hierarchical reference); a static task the design calls hierarchically (`u.st()`) or through an
  interface (`i.st()`) is elaborated as a frame body and is unchanged (below).
  `VITA-W3056 in-body @(*) reads no nets` is decided on the finished set: an `@(*)` whose only
  reads are a hierarchical call's arguments (`@(*) u.w(m, a);`) wakes without the false warning, and
  one on a hierarchical parameter (`@(*) y = u.P;`) now warns. An `@(*)` inside an automatic or
  recursive task (a class method or a function body too), or inside a static task called
  hierarchically or through an interface, is unchanged: it waits on the set taken when
  the task is elaborated — the body of a static function or task it inlines rather than the call's
  arguments, the variable a compound assignment writes, no hierarchical reference and no nested
  task call's argument — and warns from that set.
- A hierarchical function call or task enable in an `always_comb` (`y = u.f(a)`, `u.tk(a);`)
  wakes on what it reads; it woke only when the block also read a hierarchical variable. An
  in-body `@* y = u.q;` in a process or a static, non-recursive task called by its own name no
  longer panics (inside an automatic or recursive task, or a static task called hierarchically or
  through an interface, it still does).
- `.velab` format 38: a format-37 `.velab` or `.vu` is stale (exit 2); rebuild it.

### Fixed — `release` of a net driven by a delayed continuous assignment

- A `release` of a net or variable driven by a delayed continuous assignment (`assign #3 y = a;`,
  `wire #3 y = a;`, a delayed gate output, a delayed part-select of the net) gives it the driver's
  output at once (IEEE 1800-2017 §10.6.2). It kept the forced value until the right-hand side
  next changed: `y` forced to `4'h2` and released at t=7 read `0010` at t=8 and t=11, where Icarus
  Verilog, sv2v and Verilator read `0001`. A release before the driver's first output lands gives
  `x`. Only the released net is restored: when the driver's left-hand side is a concatenation, the
  other nets in it are not written. A release of a target that was not forced still changes
  nothing. A read in the same process right after releasing a net with an undelayed driver, or a
  net driven through a port connection, still sees the forced value until the drivers settle
  (queued, Q-RELIMM).

### Fixed — overlapping continuous assignments through an indexed part-select

- Two continuous assignments to one net, one of them through an indexed part-select whose base is
  the select's top storage bit (`y[3 -: 2]` on `wire [5:0] y`, `y[2 +: 2]` on `wire [0:5] y`), were
  checked for overlap at the wrong bits. A real overlap with `assign y[2] = b;` ran with the shared
  bit unresolved (`y=zz11zz`, where Icarus Verilog reads `zz1xzz`); it is now refused like its
  spelled twin `y[3:2]` (E3001). A disjoint pair (`assign y[1 -: 2] = a;` beside
  `assign y[5:2] = b;`) was refused; it now runs.
- The check now counts the bits a select actually writes: only the bits inside the net (IEEE
  1800-2017 §11.5.1), with a constant offset read as the store evaluates it — one
  self-determined expression: its widest operand's width, signed only if every operand is
  (§11.8), a string literal the unsigned integer it is (§5.9). Two selects that meet only
  outside the net (`y[5:4]` and `y[4]` on `wire [3:0] y`) were refused and now run, writing
  nothing there; so does a select whose wide constant offset is out of range although its low
  64 bits are not (`y[65'sh1_0000_0000_0000_0002 -: 2]` beside `y[2]`). An overlap at a real bit
  through a select that reaches below the net's low bit (`y[2 +: 3]` beside `y[3]` on
  `wire [10:3] y`) ran with that bit unresolved and is now refused, and so is one through an
  offset holding `$clog2` (`y[$clog2(8) -: 2]` beside `y[2]`). On a net whose low bound is not
  0 or that ascends, an offset is read only when it reaches the check as one constant of at
  most 64 bits: a literal, a parameter or localparam, or a sum of sized literals the front end
  folds (`16'hFFFF + 16'h0003`); a string literal, `$clog2`, a literal wider than 64 bits and
  any other sum are skipped there. A select whose constant offset the check does not read is
  still not counted (queued, Q-MDCONSTOFF): a multiply, a unary minus, a concatenation, a
  conditional, a function call or cast, a `$clog2` whose argument is not one non-negative
  numeric constant within 64 bits (a string, a negative signed value, an expression), a
  narrow signed sum on a `[N:0]` net, and the offsets skipped on the other nets above.

### Fixed — a 64-bit unsigned constant index with its top bit set

- A select whose constant index or offset is a 64-bit unsigned value with bit 63 set
  (`y[64'hFFFF_FFFF_FFFF_FFFF +: 2]`) was read as -1 and wrote or read bit 0 (`y=zzz1` for one
  driver, where Icarus Verilog reads `zzzz`). It is now the huge positive value it is: out of the
  net's range, so a write is ignored and a read is x (IEEE 1800-2017 §11.5.1); an unpacked-array
  slice with such an index is refused (E3009), like its 32-bit twin `m[32'hFFFF_FFFF +: 2]`. A
  signed constant keeps its signed reading.

### Fixed — a value vitamin holds for the design keeps its type

- An intra-assignment delay or event (`r = #1 e`, `r = @(go) e`, `r <= @(go) e`,
  `r = repeat (n) @(go) e`, the `$random` / `$dist_*` / `$cast` form, `$value$plusargs`) holds
  the right-hand side in the type of its destination, so the delayed write gives what `r = e`
  gives. A `real` destination took an unsigned integral copy: `r = #1 i` with `int i = -5` stored
  `18446744073709551616.0` (Icarus Verilog and Verilator `-5.0`), `r = #1 b + c` with 8-bit
  operands `300.0` instead of `44.0`; a `string` destination — whole, a queue or array element,
  a struct member, through a hierarchical name — came back empty.
- A queue assigned a pattern that reads itself (`q = '{q[1], q[0]}`) holds each element in the
  queue's element type; a `string` queue lost them.
- `@(ra[1])` on an element of a `real` array wakes on a change of the real value; it woke on a
  change of the value rounded to an integer, and at time 0 when the element started non-zero.
- `$past`, `$stable`, `$changed` keep the sampled variable's type and signedness: `$past(i) < 0`
  with `int i = -5` was false, a `real` or `string` past read back rounded or empty. Over a
  parameter, `localparam` or enum label they read the constant (`$stable(P)` failed every clock),
  also where a generate-block constant shadows a module variable of the same name.
  `$rose` / `$fell` of a `real` or `string` variable or constant, and any of them over a whole
  unpacked array, queue, dynamic or associative array, are refused by name (`VITA-E3009`), once
  per call.
- A clocking block item over a `real` samples and drives the real value. One over a `string`, a
  queue, a dynamic or associative array or an unpacked array is no longer sampled or driven:
  using `cb.x` is refused by name at the use, naming the signal (`VITA-E3009`); an item no
  statement uses runs as before. Such an item read blank, `0` or `x` (the backends disagreed),
  and a string output never reached its signal.
- A waveform dump of a clocking holder or an SVA previous-value register over a `real` now
  declares it `real`; the one over a `string` is no longer dumped.

### Added — a concatenation target in a function or task body

- `{a, b} = e;` inside a function or task that runs in its own activation (OpenTitan's
  `tlul_pkg::get_cmd_intg`, the VeeR testbenches' `dasm16_ciw`) now runs: `e` is evaluated once
  and each target takes its slice, most significant first, so `{a, b} = {b, a}` swaps. It was
  refused before (E3009), and a time-consuming `automatic` task wrote it wrongly at exit 0
  (`{hi, lo} = 8'hb6` printed `r=21` where Icarus Verilog, sv2v and Verilator print `r=b6`).
- Still refused, by name, over a target local to the function or task: an intra-assignment delay
  or event (`{a, b} = #1 e;`), a hierarchical target, an index that reads anything but the
  routine's own locals (another target of the same concatenation, a module variable) or calls a
  function, and a `real` or `string` target. A time-consuming task wrote these wrongly at exit 0
  before.

### Added — an assignment pattern into a slice of an unpacked array

- `v[1:0] = '{a, b};`, `v[1:0] <= '{a, b};`, `v[k+:2] = '{…}`, `m[i][3:2] = '{…}` and
  `v[1:0] = '{default: x}` assign element by element; the pattern's leftmost element goes to the
  slice's left index (the VeeR EH1 testbench's `wb_valid[1:0] <= '{a, b};`). Each bound must be a
  single constant (a literal, a parameter or a genvar; an arithmetic bound such as `A+1` is
  refused for now) and the slice must run in the array's declared direction.
- A blocking `=` slice pattern takes constant elements only (literals, parameters, enum labels);
  `<=` takes any elements. A blocking one over variables is refused for now: written element by
  element, a later element could read an earlier element's new value.
- Refused, by name: a slice against the declared direction, a variable bound, a pattern whose
  count differs from the slice's, and any other value into a slice. A packed value into an unpacked-array slice (`v[1:0] = 2'b11;`,
  `assign v[2:1] = x;`) wrote element 0 at exit 0 before; it is now refused, as Icarus Verilog,
  sv2v and Verilator refuse it.

### Fixed — a non-ANSI port array keeps its declared direction

- A whole-array assignment pattern into an unpacked-array port declared in the non-ANSI style
  (`module top(o); output logic [7:0] o [3:0];`) filled the elements in reverse:
  `o = '{1, 2, 3, 4}` printed `o[3]=04`; it now prints `o[3]=01`, as Icarus Verilog, sv2v and
  Verilator do.

### Fixed — a negative zero prints its sign

- A `real` holding IEEE 754 negative zero now prints with its sign, as C's `printf`, Icarus
  Verilog and Verilator render it: `%f` `-0.000000`, `%e` `-0.000000e+00`, `%g` `-0`, with any
  width, precision, `-` or `0` flag, `%t`, `$sformatf`, `$monitor`, an argument with no format,
  `%p`, and the VCD value change `r-0`. `%+f` of it prints `-0.000000` (it printed `+0.000000`).
  vita printed `0`, `0.000000` and `r0` before. The stored value is unchanged: a `-0.0` literal,
  `-(0.0)`, `-5.0*0.0` or `$ceil(-0.3)` holds -0.0 (IEEE 754, as Verilator); Icarus Verilog holds
  +0.0 for those constants and prints `0.000000`. `%d` still prints `0`.

### Fixed — events on real values

- A store that only flips the sign of a zero in a `real` / `realtime` variable (`+0.0` to `-0.0` or
  back, the one pair IEEE 754 calls equal) no longer wakes an `@(r)`, `always @(r)`, `@*`,
  `always_comb`, `always_latch` or static deferred assertion — at time 0, through a port, a
  continuous assign, a `force`, a non-blocking assignment, an unpacked-struct member, an array
  element or a `real d[]` element included. It is still a change of the stored value: continuous
  assigns and `force` expressions reading it re-evaluate, the dump and `$monitor` record it, and a
  `wait` condition over it is evaluated again. Every other change of the bits stays an event (a NaN
  payload or sign, `1.0` to `-1.0`). Icarus Verilog wakes nothing on such a store; Verilator re-runs
  `always_comb` and `@*` blocks.

### Added — `$readmemh` / `$readmemb` into an associative array

- `$readmemh` and `$readmemb` load an associative array — `bit [7:0] mem [bit [31:0]];`, `[int]`,
  `[longint]`, `[time]` or any typed integral key — local, in a generate scope, or named through an
  instance path (`$readmemh("program.hex", lmem.mem)`, the VeeR EH1 / EL2 testbench). Each address the
  file supplies creates or overwrites one entry; entries it does not name keep their value. It was
  refused with `VITA-E3009` (`a dynamic-storage handle has no whole-value surface`, or `hierarchical
  read of lmem.mem is unsupported`). The start / finish window follows the fixed-size memory rules.
- Refused rather than run wrong, with `VITA-W4023` and the load stopped there: an address that is not
  a value of the key type (an `@` line, a start or finish argument, or the address after the last word
  — Verilator truncates it to the key), a word before any `@` into a signed key with no start
  argument, an x / z start or finish, and an address or data word with a character that is not a digit.
  Refused at elaboration (`VITA-E3009`): a `[string]` key, an element type that is not integral (a
  class handle), and an array that a `wait` condition reads (directly, through `num()` / `exists()` /
  `size()` or an element, hierarchically, or inside a called function) — a `wait` over an
  associative array does not wake when its elements are written. An element select as the target
  (`$readmemh(f, mem[5])`) keeps its `VITA-W4023` `$readmem target is not a memory`.
  `$writememh` / `$writememb` of an associative array stays refused.

### Added — associative arrays indexed by a type

- An associative-array index written as a packed or integral TYPE parses and runs: a vector
  (`bit [7:0] mem [bit [31:0]];`, `[logic signed [15:0]]`, `[bit [1:0][3:0]]`, a parameter-sized
  `[bit [W-1:0]]`), an atom with an explicit signing (`[int unsigned]`, `[byte signed]`), and a typedef or enum
  name (`[addr_t]`, `[p::addr_t]`). It was refused with `VITA-E2002` (`expected expression, found
  keyword 'bit'`) — the VeeR EH1 / EL2 testbench memory. Every index is converted to the key
  type before it is stored or looked up, so `m[259]` on a `[bit [7:0]]` array is key 3, as in
  Verilator.
- Refused by name (`VITA-E3009`) rather than run wrong: a key of 64 unsigned bits (`longint
  unsigned`, `bit [63:0]` — vita orders keys as signed 64-bit values) or wider; a `foreach` over a
  typed key that is not 32-bit signed (its loop index is declared `integer`); a `first` / `next` /
  `last` / `prev` variable whose type is not the key's; an index-returning locator or `item.index`
  over a typed key (vita answers the element's position); `%p` of a typed SIGNED key (vita would
  print a negative key 64 bits wide); a whole-array copy between two key types, or between a typed
  key and a keyword one (`[int]`); a bare `'0` / `'1` / `'x` / `'z` as a typed key's index, whose width has no
  settled reading. A name in brackets is a key type only when the source uses it as nothing else: a
  `parameter`/`localparam` shadowing an imported or outer typedef still sizes a fixed array.
- The keyword spellings `[int]`, `[integer]`, `[byte]`, `[shortint]` and `[longint]` are unchanged:
  their index is not cast to the key type (a known divergence from IEEE 1800-2017 §7.8.4, listed
  in the limitations). A struct, `enum bit [N]` or type-parameter key name is refused at parse (`VITA-E2002`).

### Fixed — reading a key an associative array does not hold

- Reading a key an associative array does not hold (or an x/z key) returned `x` whatever the element
  type, so the counter idiom `int cnt [string]; cnt["a"]++;` gave `x` where Verilator gives `1`. A
  2-state element (`bit`, `int`, `byte`, …) now reads `0`, a 4-state one still `x` (IEEE 1800-2017
  §7.8.6); the `VITA-W4020` warning says which (`read 0` / `read X`).

### Added — a function that writes a select of its return variable, called from an expression

- A static function whose straight-line body assigns a bit-, part- or indexed part-select of its
  return variable (`decode2_4[3] = in[1] & in[0];`, `countones[1:0] = …;`, `f[4 +: 4] = …;`),
  called from a continuous assignment, `always_comb`, `always @*`, `initial` or another
  function's body, was refused (`VITA-E3009 function countones body is not reducible to an
  expression (control flow)`). Each select write now merges into the return variable's running
  value: the selected bits take the value sized to the select, every other bit keeps what the
  body gave it so far, and a bit the body never writes is x. A select partly out of range
  writes its in-range bits and one wholly out of range writes nothing (IEEE 1800-2017 §11.5.1).
  Every value matches Icarus Verilog and sv2v → Icarus Verilog; Verilator, being 2-state, prints
  0 or 1 where they print x, and writes a select partly out of range differently. VeeR EL2
  `countones` and EH1 `decode2_4`, `decode3_8`, `encode8_3` run as written.
- The merge applies only where every name the body or its declarations resolve is declared by
  the body and assigned before it is read, and every declaration range is written in literals
  (an owned package function's may name its package's constants): the body is inlined where the
  call is, so anything else would bind the caller's same-named object. Still refused, naming the
  reason: an index or bound that is not a literal constant expression, a parameter, module
  signal, package item or call in the body, a local read before it is assigned or after its
  block, a name declared twice, a local with an initializer, a range naming a constant, a value
  with an effect (`$random`, a call), a reversed part-select and a nested select. A select under
  control flow, an `automatic` or 2-state-return function and a `return`-bodied one keep taking
  the frame lowering, as before.

### Fixed — a struct, record or enum variable read where its type name is declared again

- A variable, port, parameter, formal or class property of a packed struct, union, unpacked
  struct or enum type, and a struct member whose own type is a packed struct or union, was tied
  to its type by name: every member read or write, `'{…}`, enum method and nested member chain
  looked the name up again where it stood. Inside a function, task, `begin` block, generate block
  or class method that declares its own type of that name, the outer variable was read through
  the inner type at exit 0 — `o.f.x` in a function declaring its own `in_t` printed `q=0X` where
  Icarus Verilog and Verilator print `q=10`, a module `st s` read in such a function `q=63` for
  `q=52`, an enum variable's `.next()` the inner type's labels. Each binding and each nested
  member now keeps the type declaration it was declared with, and every read uses it.
- A variable declared before its scope declares or imports another type of the same name keeps
  the type it was declared with (IEEE 1800-2017 §26.3, as Icarus Verilog reads it; Verilator and
  sv2v take the later type).
- A class inheriting a property whose type name means another type where the derived class
  stands — a `$unit` base used in a module that declares or imports that name, a base declared
  before an `import` — was refused (`VITA-E3010` / `VITA-E3009`); it now reads the type the base
  declared the property with. An enum property of a `$unit` base stays refused in a module's
  derived class.
- A typed assignment pattern `T'{…}` whose nested member type is declared again between `T` and
  the pattern was refused (`VITA-E2002`); the member is now laid out by its declared type.
- Unchanged: which type a name denotes where a variable is declared, when a scope leaves an outer
  type of another kind under the name (a vector typedef over an imported struct, an unpacked
  struct over a module struct, a plain formal named like a module struct variable) — ROADMAP §2.

### Fixed — a block under a timing control declares its own variables

- A `begin … end` that is the body of a timing control — `#1 begin`, `@(e) begin`, `wait (c) begin`
  — in an `initial` or `always` process of a module, a generate block or an interface had
  its declarations dropped: `logic [7:0] x;` in it was the module's same-named variable, so the
  block's writes changed that variable at exit 0 (`inner=000000aa outer=000000aa` where Icarus
  Verilog, sv2v and Verilator print `inner=aa outer=11111111`), and with no such variable the block
  was refused with `VITA-E3010`. It now declares its variables as the same block does with no
  timing control above it: each its own type, width and lifetime, a static initializer run once
  before time 0, the waveform scope of that block. Refused with `VITA-E3009` instead of taking a
  wrong value: an `automatic` local in a `fork … join_none` / `join_any` arm that a loop or an
  `always` spawns again while an earlier one is still live and that can wait, a `$strobe` /
  `$monitor` read of a local whose flattened net only blocks under a timing control share, and a
  local whose block reaches — directly or through other routines — a static task (or `function
  void`), a package routine or a `let` that names it too: vita lowers that body inside the block,
  so the callee's own name would read and write the local.
- In a task or function body such a declaration is refused with `VITA-E3009` (it was `VITA-E3010`,
  or it took the value of a same-named variable of the task or the module).
- `%m` in a named block whose local shadows a module variable printed an internal scope
  (`t.$blk$40.blk`); it prints `t.blk`.
- A multi-dimensional packed local of a static task (`logic [3:0][7:0] x;`, a typedef of one, or
  the element of an unpacked array) was only as wide as its first dimension, so `x[1]` read one
  bit and `$bits(x[1])` was 1; it now has its full width and its elements, as in an `automatic`
  task.
- A package task that calls a function of its package only inside a timing control
  (`#1 o = k(1);`, `wait (k(0) > 5)`, a delay `#(k(1))`) called the importing module's
  same-named function, or was refused with `VITA-E3010` when there was none; it now calls its
  package's. A static task that recurses only inside a timing control is no longer refused as
  recursive.

### Added — typed assignment patterns `T'{…}`

- A typed assignment pattern (IEEE 1800-2017 §10.9) — `return meta_t'{slot.pol, slot.stage,
  slot.v, slot.ver};` in OpenTitan's `keymgr_dpe_pkg` — was refused at parse with `VITA-E2002`
  ("expected ';' after return, found '''"). For an unsigned packed struct `T` (bare, imported or
  `pkg::T`) it now runs wherever an expression can stand — a `return`, an operand, a `?:` arm, a
  replication, an argument, a port actual, a parameter or declaration initializer, a constant
  function — with the value assigning the untyped pattern to a `T` variable stores: positional,
  keyed or `default:` elements, each sized to its member, a 2-state member reading x and z as 0,
  a nested member recursed. Refused by name (`VITA-E2002`): a `struct packed signed`, union,
  unpacked struct, array or vector `T`, a struct laid out per instance (Verilator and sv2v
  disagree wherever a signed struct's sign is read); a `T` whose newest declaration or import,
  where the pattern stands, is another kind of type than a packed struct (a vector, an enum, an
  unpacked or per-instance struct, a type parameter — or an alias of such a name); a nested
  `'{…}` for a packed-union member; and a select after the pattern. Untyped patterns are
  unchanged.

### Fixed — a reversed part-select in an `if` arm the run never enters

- A part-select whose bounds run against the net's direction (`tid[W-1:W-CL]` with
  `CL = $clog2(1) = 0`) inside an arm of a procedural `if` whose constant condition never selects
  that arm (`if (S_COUNT > 1)`, or the `else` of a condition that is always true) was refused with
  `VITA-E3009`. It now runs, as its generate twin does and as Icarus Verilog (which elaborates only
  the arm it takes) and Verilator (a `SELRANGE` warning) run it. This opens alexforencich
  `axis_arb_mux` at `S_COUNT=1`, `axis_switch` and `axis_ram_switch` at `S_COUNT=1` with
  `M_COUNT` above 1 (at `M_COUNT=1` a zero-width indexed select stays `VITA-E3009`), and
  `pcie_us_axi_dma`, `pcie_us_axi_dma_wr`, `pcie_us_axi_master` and `pcie_us_axi_master_rd` where
  `AXIS_PCIE_DATA_WIDTH` leaves a wider-bus arm dead (64, and 128 for the DMA engines). A reversed
  select the run can reach stays `VITA-E3009` (IEEE 1800 §11.5.1), as does one under a condition
  that reads a variable, calls a function or `$clog2`, does arithmetic, has an x/z bit, compares a
  string, a real or a wider-than-64-bit constant, or reads a hierarchical name (`$bits(u.X)`,
  `u.P`, a generate block's `blk.L`), in a `case` item or a `?:` arm, in a static initializer, an event expression or a hierarchical select, and on a
  multi-dimensional packed array.

### Fixed — an indexed part-select of width zero or less in a constant position is refused

- A constant indexed part-select whose width is 0 or less (`P[0 +: N]` with `N = 0` or
  `N = $clog2(1)`, `P[1 -: 0]`, a negative sized width) has no value (IEEE 1800-2017 §11.5.1). In a declaration bound
  — a variable, net, port, typedef, function return or local, typed parameter, unpacked dimension —
  both constant folds declined it and the declaration silently took one bit (or 32 bits, or eight
  elements) at exit 0, where Icarus Verilog, sv2v and Verilator refuse it. It is `VITA-E3009` at the
  width now, with the text the same select already has at run time. A
  generate-case label read before the match (`case (1) P[0 +: N]: …`) was skipped silently and the
  default arm taken; it is `VITA-E3010`. A parameter value or a generate condition holding one was
  already refused, and the message now names the zero width instead of "has no constant-fold arm".
- The claim is made only where the width is the value of the scope that declares the select:
  where its text lies in the module or interface being elaborated and each name in it binds there
  as that text sees it, with no net, variable, `real` or `string` of the same name closer in. A
  package routine or typedef, a `$unit` routine, and a module typedef or routine read inside a
  generate block or loop that redeclares one of its names are folded where they are used, so a
  same-named constant there could stand in for the right one; they keep the previous behaviour,
  as does a width a function call or `$bits` computes, and any design an earlier error already
  refused.
- A negative sized signed literal width in a declaration bound (`logic [P[0 +: -4'sd1]:0] x;`) is
  refused like `f[0 +: -4'sd2]` at run time. Icarus Verilog and sv2v read the unsigned bit pattern
  instead, and Verilator answers the same 4-bit value two ways (it accepts `-4'sd1` and refuses
  `4'shF`), so no tool decides this axis; the standard's positive width does. A signed parameter
  holding a negative width (`localparam logic signed [3:0] N = 4'sb1000;`, then `P[0 +: N]`) is
  still read as its unsigned bit pattern in a constant position (ROADMAP §2).

### Changed — DPI-C and UVM are no longer permanent non-goals

- DPI-C (`import` / `export "DPI-C"`) moves from the permanent non-goals to planned work, the import half
  first; until it lands both are refused as before (`VITA-E2002`). UVM moves to the conditional long-term items
  with its prerequisites listed. README, the manual's introduction and limitations chapter, and the scope
  document say so. The limitations chapter also called a VHDL front end a permanent non-goal; it now says
  what the roadmap already did: a conditional long-term item.

### Added — a deferred immediate assertion as a module item

- `[name :] assert #0 (c) …;`, `assert final`, `assume #0` and `assume final` written directly in a
  module, an interface or a generate block (IEEE 1800-2017 §16.4) were refused at parse with
  `VITA-E2002` ("expected `property` after `assert`/`assume` at module level"). Each now runs as
  the `always_comb` the standard says it is treated as: checked at time 0 and whenever a signal it
  reads changes, its report maturing in the Observed (`#0`) or Reactive (`final`) region, a label
  naming its scope (`%m` reads `top.name`). Verilator prints the same reports; Icarus Verilog
  rejects deferred assertions and sv2v drops them. In a package or a program the form stays
  `VITA-E2002`, as does a simple `assert (c);` outside procedural code and an item whose action
  block declares a variable (vita would bind it to the module's same-named one). VeeR EH1 under
  its default `ASSERT_ON` now parses past these items. A design that also calls an
  assertion-control task (`$assertoff`, `$asserton`, `$assertkill`, `$assertcontrol`,
  `$assertfailoff`/`on`, `$assertpassoff`/`on`, `$assertnonvacuouson`, `$assertvacuousoff`) is
  refused with `VITA-E3009` naming the item and the call: vita's assertion control does not reach
  an immediate or deferred assertion yet, so the item would keep reporting while assertions are
  off.

### Fixed — `$bits` of a select in a constant position

- `$bits` of a bit-select, a part-select or an indexed part-select of a packed vector, of a
  packed-struct member (`$bits(s.bus)`, `$bits(s.bus[11:4])`), or of a concatenation of them
  (`$bits({e.f, e.bus})`, OpenTitan's `prim_edn_req` under otbn) was refused with `VITA-E3009`
  wherever a constant is needed: a `localparam` value, a range, a generate condition or loop, an
  unpacked dimension, and a parameter override — VeeR EH1's `dff #(2*$bits(sig[5:4]))` kept the
  child's default with `VITA-W3056` and stopped with `VITA-E3009`. These now take the select's
  width (§11.5, §20.6.2), as vita's own runtime `$bits` already did and as Icarus Verilog,
  sv2v → Icarus Verilog and Verilator do — in the module's own top level (a declaration, a range,
  an override, a top-level generate construct's condition or loop header), over a module-level
  name or an ANSI vector port (OpenTitan's `$bits(h.src)` of a struct port, row-9 R10) that no
  nested scope of the module (generate block, routine, begin-block, assertion action) declares
  again, nor any enum label, folded in the module's own scope — a module typedef used inside a
  generate block declines. Inside a nested scope, an interface or a package function, and for a
  select of a multi-dimensional packed array, a string index, an unpacked-array slice or a
  hierarchical name, the refusal stays; a runtime position there keeps its lowering's answer. Inside
  a part-select bound or an indexed width the constant-edge decision still refuses such a `$bits`.
  `$signed` takes no `real`, `realtime` or `event` operand, and neither takes nor selects a class
  handle or a virtual interface.

### Fixed — a part-select width, an indexed width and a replication count read their value

- vita now decides the value of every part-select width (`f[m:l]`), indexed part-select width
  (`f[b +: w]`, `f[b -: w]`) and replication count (`{n{…}}`) once, as IEEE 1800 defines it:
  each bound a self-determined constant expression, a `[m:l]` width `|m - l| + 1` in the
  declared direction. Before, the simulator read the lowered expression with a fold that
  clamped every value at 2^24, could not go below zero and did not wrap, so it read the wrong
  number at exit 0:
  - a width or count computed from values at or past 2^24 — address constants
    (`f[MEM_END - MEM_BASE : 0]` with `MEM_BASE = 32'h1000_0000`), `32'h1000_0004 -
    32'h1000_0000` — read as one bit, zero copies or a high-impedance write (`r=00000001` where
    Icarus Verilog, sv2v and Verilator print `0000000f`; `{8'hA5, {(A + 2 - A){1'b1}}}` printed
    `a5` for `297`);
  - a width or count over a generate-block or instance parameter that wraps at its own width
    or is negative (`f[gb.U + 6 : 0]` with `U = 32'hFFFF_FFFE` selected 32 bits, not 5;
    `f[gb.N + 6 : 0]` with `N = -2` too; `{8'hA5, {(gb.BIG + 4){1'b1}}}` with `BIG =
    32'hFFFF_FFFC` replicated where all three tools print `a5`);
  - a narrow or signed generate-block parameter in a bound (`localparam logic signed [7:0]
    S`), and a task output copied to such a target (`t(a[gb.HI - gb.LO : 0])`).
- An ascending net's part-select whose bounds fold only after elaboration (`g[2:$size(arr)]`,
  `g[gb.A:gb.B]` on `logic [0:31] g`) read and wrote one bit, and its continuous-assign twin
  reported a false `VITA-E3001`; it selects the bounds' width.
- Two continuous assigns to disjoint parts of one net whose widths fold only after
  elaboration (`assign w[gb.U + 6 : 0] = …; assign w[31:5] = '0;`) reported a false
  `VITA-E3001` multiple-driver error; the widths are decided before that check.
- A fill literal (`'1`, `'0`) whose context is a target or an operand whose width folds only
  after elaboration (`a[gb.L-1:0] = '1;`, `a[u.W-1:0] <= '1;`, `assign w[u.W-1:0] = '1;`,
  `(f[gb.L-1:0] == '1)`, `case (f[gb.L-1:0]) '1:`) was sized as one bit or as 32 bits; it now
  takes the final width (Icarus Verilog, sv2v and Verilator agree), through every operator that
  passes the context on, in an always_ff, always_comb or function body too. A fill inside a
  comparison, a logical or a reduction operand, or a call argument keeps its own region.
- An intra-assignment delay or event (`a[gb.L-1:0] = #1 f;`, `= @(posedge clk) f[0]`, also into
  a hierarchical target `u.g = #1 …`) captured the right-hand side at one bit when the target
  width folds only after elaboration; the capture now holds the right-hand side at its own
  width, which is exact when the target is no wider or the value only zero-extends.
- `VITA-E3009` (error, at the bound) where vita has no right value to give:
  - a capture whose right-hand side is narrower than such a target and depends on the width
    it is evaluated at — signed, holding a `'1`, `'x` or `'z` fill, or with
    `+ - * ** << <<< ~^ ^~`, unary `~` or `-` at the top (`a[gb.L-1:0] = #1 4'hf + 4'h1;`,
    Icarus Verilog `10`; a `'0` capture zero-extends exactly and runs) — and an `'x` or `'z`
    fill sized before such a target;
  - a streaming concatenation padded before such a target is known to be wider;
  - a negative indexed width, including a negative literal (`f[0 +: -1]`, `f[0 +: -4'sd2]`,
    `f[7 -: -1]`, which read the whole net or `xxxxxxxx`), and a zero one (`f[0 +: 0]`, IEEE
    §11.5.1, which read `0`), including one a function computes from a variable it never
    assigns (an x value vita's constant interpreter reads as 0, so the refusal names both);
  - a negative replication count, `[m:l]` bounds out of order for the declared direction, and
    a zero count outside a concatenation, also when they fold only after elaboration;
  - a `[m:l]` width above 1048576 bits from bounds that are not two literals
    (`f[WP[71:40]:0]`); a literal bound of the same width runs as before;
  - a width or count with no value vita can decide: arithmetic over the bits of a parameter
    wider than 64 bits (a member of a wide packed-struct parameter, `f[pt.HI-1:0]`, VeeR EL2's
    fetch address; `{(WP[7:0]+1){1'b1}}`), a parameter wider than 64 bits declared with a
    non-zero low bound (`[79:8]`), `*` or another operator over a generate-block or instance
    name, a constant function the elaborator does not fold (a `case` body), a variable, or an
    x/z value (Icarus Verilog and Verilator refuse an x-valued count and `+:` width;
    Icarus Verilog reads an x-valued `[m:l]` bound as an all-x select). These read one bit,
    zero copies or the whole net before. Assigning the bits to a narrower `localparam` first
    folds.
- The check is made on the code as written, not on what runs: such a width or count in a
  function or task that is never called, in a branch never taken, in a package function that
  is imported but never called, or in a module elaborated only because nothing instantiates
  it is refused, although Icarus Verilog and Verilator run those designs. A width of 1 or a
  count of 0 that the old reading happened to match is refused as well.
- A negative literal bound (`x[-1:0]`) keeps its old one-bit read and whole-net write: Icarus
  Verilog and sv2v refuse it as out of order, Verilator reads two bits.
- The artifact format is 36: an artifact written by an earlier vita meets the header check
  (`E-ART-FORMAT-MISMATCH`, exit 2) instead of running a width it did not decide; elaborate it
  again.

### Added — an anonymous packed struct or union as a struct member

- `typedef struct packed { struct packed { logic q; logic qe; } tx_done; … } t;` — a member whose
  type is an anonymous `struct packed { … }` or `union packed { … }`, the shape of every
  OpenTitan `*_reg_pkg` — was refused at parse with `VITA-E2002` ("expected a net/var type in a
  struct/union member, found keyword 'struct'"). It now behaves exactly as the same member
  written with a named typedef does: `r.tx_done.q` reads and writes its bits, a `'{…}` pattern
  recurses into it, `$bits` counts it, and a package's type keeps its layout through `import`,
  `import p::t` and `p::t`, at any nesting depth and in a struct or union typedef in a module,
  a package, `$unit`, a function or a generate block. Packed dimensions after an anonymous
  member's body (`struct packed { … } [1:0] m;`) and an unpacked anonymous member stay
  `VITA-E2002`, as do the named spellings vita refuses; nesting deeper than 64 levels is refused.

### Fixed — a `reg`, `integer`, `int` or `real` takes one continuous `assign`

- IEEE 1800 §6.5 lets a variable be written by one continuous assignment, and §6.11.2 makes `reg`
  and `logic` one type. vita refused every `assign` to a variable that is not `logic` — `reg`,
  `integer`, `time`, `real`, `realtime`, `bit`, `byte`, `shortint`, `int`, `longint`, a 2-state
  packed struct, an `output reg` port, a `reg` array — with `VITA-E3018` ("continuous assign
  drives variable … (declare it wire/logic)"), IEEE 1364's rule; Icarus Verilog (`-g2012`) and
  Verilator run them. Such an `assign` now runs when it is the variable's sole writer, calls no
  function, and drives all of it — the whole variable, or every element of an unpacked array once
  at a constant index — with Icarus Verilog's values (a 2-state target reads x as 0, a delay, time 0 and the wake of
  a process waiting on it included). With another writer — a port connection, a task body, a
  hierarchical write, a system task's output argument, a generate-block or interface `assign`, a
  `force` — with a function call on the right-hand side, for a built-in gate's output, or with
  part of the variable left undriven, `VITA-E3018` stays, at the `assign`, and names the reason. A variable `VITA-E3001` already reports (two `assign`s, or an `assign` beside
  a process or an initializer) no longer prints `VITA-E3018` beside it. A `string` or class-handle
  target keeps the old `VITA-E3018`.
- New warning `VITA-W3062` (`W-ELAB-CONT-ASSIGN-VAR-1364`): such an `assign` to a `reg`,
  `integer`, `time`, `real` or `realtime`, in a file whose name ends in `.v`, runs and warns that
  IEEE 1364 forbids it (Icarus Verilog `-g2005`: "Variable 'y' cannot be driven by a continuous
  assignment/module."). It is the only behaviour vita bases on a file's extension.
- A non-ANSI 2-state output port with no unpacked dimension (`output bit y;`, `output int z;`)
  now reads an x written to it as 0, procedurally as well as continuously, and `$typename` names
  its type (`int`, not `logic signed[31:0]`); it kept the x before.

### Fixed — an integral value converts to real bit by bit, at its own width and sign

- IEEE 1800 §6.12.2 reads each x or z bit of an integral value converted to real as 0. vita
  read the whole value as 0.0 when any bit was x or z, and when the value was wider than 128
  bits: `real r = a;` with `a = 4'bx011` stored 0.0 where Icarus Verilog stores 3.0, and so did
  a real operator's integral operand (`a + 1.5` was 1.5, `a < 2.5` was 1), a ternary's integral
  arm, `$itor` and `real'()`, `$sqrt` and the other real functions, `$rtoi`, `%f` / `%e` / `%g`,
  a `real` port (whose `always @(x)` then never woke) and a `real` subroutine formal. Every lane
  now converts per bit and adds the set bits least significant first, as Icarus Verilog does,
  so a value past 53 bits rounds as there too (`64'hC000_0000_0000_0401` is
  13835058055282163712.0; vita printed the correctly rounded 13835058055282165760.0).
- A constant converted to real keeps its width and sign: `localparam real R =
  64'hC000_0000_0000_0401;` was -4611686018427386880.0 (the 64-bit pattern read as signed),
  and so were an unsigned 64-bit parameter, package constant, override, `defparam`, `-G` value,
  unsigned constant-function result or `time'()` cast converted to real; `generate if
  (64'hC000_0000_0000_0401 > 1.0e19)` took the `else`, and `65'd5 - 65'd7` converted the
  64-bit wrap (-2.0). A real parameter whose integral initializer is wider than 64 bits now
  binds instead of being refused. A constant with an x or z bit is still refused where a real
  constant is required.

### Changed — a variable driven by a continuous `assign` takes no other driver

- IEEE 1800 §6.5 allows a variable one continuous driver and nothing else, and §10.3.2 forbids
  initializing it in its declaration. A `logic` variable or an `output logic` port driven by two
  whole `assign`s (`assign y = en0 ? d0 : 1'bz; assign y = en1 ? d1 : 1'bz;`) or gate outputs,
  or by an `assign` or gate plus a write in a plain `always` / `always @*`, an `always_latch`, an
  `initial` or a `final`, a procedural `assign`, or a declaration initializer (`logic y = 0;
  assign y = a;`), is now the error `VITA-E3001` (`E-ELAB-MULTIDRIVER`), reported once per
  variable at the second driver, the procedure or the declaration; the design exits 1. Before, it
  ran at exit 0: two `assign`s were resolved as if the variable were a `wire` (`y=x` on a
  conflict), the other shapes kept whichever writer ran last, and an `always_latch` beside the
  `assign` drew only the warning `VITA-W3060` (which stays for an `always_latch` sharing a
  variable with another process when no `assign` drives it). Icarus Verilog refuses all of these; Verilator reports most of them.
  To have several drivers resolved, declare the signal a net (`wire`). A `force` over the `assign`
  stays legal (§10.6.2). Not checked yet: a select or element write, a write through a task, a
  hierarchical name or a system task's output argument, and a port binding, a UDP instance, a
  generate block or `generate … endgenerate` region, or an interface body driving the same
  variable. A whole `assign` beside a concatenation or a delayed `assign` of the same
  variable was already refused, by the unlocated line ``net `t.y` driven by multiple overlapping
  continuous assignments``; that line is now this located error instead.

### Changed — an `always_ff` that IEEE 1800 §9.2.2.4 forbids is an error

- An `always_ff` must contain exactly one event control and no blocking timing control (IEEE 1800
  §9.2.2.4). One with two (`always_ff @(posedge clk) begin q <= d; @(posedge clk) q <= ~d; end`,
  or `always_ff @(posedge clk) q <= @(negedge clk) d;`), with none (`always_ff q <= d;`), or with
  a `#` delay, a `wait`, a `wait fork`, or a blocking assignment with an intra-assignment `#` or
  `@` (`q = #1 d`) is now the error `VITA-E3061` (`E-ELAB-ALWAYS-FF-TIMING`), and the design exits
  1. So is one with an event control inside a `fork`, or with no header and only an
  intra-assignment `@` (`always_ff q <= @(posedge clk) d;`): neither would ever suspend. And,
  stricter than the IEEE text, one with no header whose one `@(…)` some pass can miss — inside an
  `if`, a `case` or a loop, or after a loop or a `disable` (`always_ff begin if (en) @(posedge
  clk) q <= d; q2 <= d; end`), which cannot run, and which Icarus Verilog also refuses. The
  message says which rule the block breaks. Before, such a block ran — with no diagnostic when it
  had a header, or as an edge process armed on nothing under `VITA-W3056` when it did not. Icarus
  Verilog refuses every one of these shapes; Verilator runs most of them. A non-blocking
  `q <= #1 d` stays legal, and an event control or a delay inside a task the block calls is not
  counted.

### Fixed — `always_ff` with its event control in the body, and `always_ff @*`, run

- Two legal `always_ff` forms have no edge list in the header: no header at all, with the one
  event control in the body where every pass reaches it (`always_ff begin @(posedge clk) q <= d;
  end`), and `always_ff @*`.
  Both were armed on nothing, so the block never ran and everything it wrote read `x`, with only
  the warning `VITA-W3056` ("always_ff requires an explicit @(edge ...) list"). They now run as
  the `always` written the same way — the self-timed `always` and `always @*` — and print what
  Icarus Verilog, Verilator and sv2v print (`1 0 1 1 1` where vitamin printed `x` five times).

### Fixed — an output port that is a variable is checked for two drivers

- An `output` port written with a data type and no net type (`output logic y`, `output reg y`,
  `output int y`, a typedef, enum or struct type, a non-ANSI `output reg y;`) is a variable
  (IEEE 1800 §23.2.2.3), and the single-driver check skipped it: two `always_comb` writing it, or
  an `always_ff` and an `always @(*)`, ran at exit 0 — under a testbench printing whichever writer
  ran last (`y=1`; Icarus Verilog `y=0`) — where the same design with `logic y;` in the body stops
  with `VITA-E3001`. The port now gets its body twin's code, severity and clause (`VITA-E3001`, or
  the warning `VITA-W3060` for an initializer under `always_ff` and for an `always_latch` pair), and
  the message names the port. Such a design now exits 1. Verilator reports `MULTIDRIVEN` on each
  error shape but one: an unpacked-array output port written whole by two processes, which Icarus
  Verilog and Verilator both run, with different values (`y0=3 y1=5` and `y0=5 y1=3`), is an error
  too, as its body twin already was (IEEE 1800 §9.2.2.2). `input`, `inout`, `output wire` and
  implicitly typed outputs are nets and unchanged.

## [0.2.1] — 2026-10-05

**A 30,000-line SystemVerilog core runs.** lowRISC's Ibex RV32 core joins the workload corpus as its
first SystemVerilog design and runs to Verilator's pinned digest, so the corpus is 11/11. Most of
the release is what that took: imports and package routines that bind each name once and in the
scope that declares it, parameters and type parameters that keep their declared type and width
through overrides and constant folds, generate-scope names and `%m` that print what both reference
tools print, and assignment patterns typed by their target.

The other theme is time zero and event order, checked against Icarus Verilog and Verilator: an
`always_comb` / `always_latch` implicit pass waits for its inputs, a continuous assign's function
runs once after the `initial` blocks, processes due at one time resume in the order they were
scheduled, and `$finish` ends the run at the end of its time step. On the native backend, programs
of one instruction skip the interpreter, and `run.json` says why an expression left the compiled
lane.

Since 0.2.0: 400 commits, `format_version` 29 → 35, 71 diagnostic codes (was 68). The version
bump itself is not an artifact gate — `verify_header` compares the semver MAJOR only — but the
`format_version` change means every `.velab`/`.vu` written by 0.2.0 is refused and must be
regenerated. Three changes can alter an existing run's outcome: two drivers on a variable written
by `always_comb` or `always_ff` are an error (`VITA-E3001`) wherever both reference tools reject
the design; a known out-of-range array index is a warning, so such a run exits 0; and several
printed hierarchical names changed (see "Changed — hierarchical names printed by this release").
The MAJOR stays 0 while [docs/ROADMAP.md](docs/ROADMAP.md) §2/§3 carry open correctness items.

### Fixed — a continuous assign's function runs once at time 0, after the `initial` blocks

- A function reached from a continuous assign ran at time 0 before any `initial` had written its
  inputs, on `x`, and then again on the written values: `assign y = f(a, b);` beside
  `initial begin a = 0; b = 1; … end` printed `f t=0 x=x z=x` before `f t=0 x=0 z=1`; a `unique` /
  `priority` miss in it, or in anything it calls (a class method through a handle included),
  reported `VITA-W4031` at time 0; an immediate `assert` failed with `VITA-E4003` and the run exited
  1; a `$fatal` ended the run at time 0. Icarus Verilog and Verilator call it once at time 0, on the
  written values. Now such an assign (one whose function reaches a system task, `$random` or a body
  vitamin cannot follow, or that reads a class handle) and every assign reading its output wait
  until every `initial` and `always` has run its first time-0 slice, then run in dependency order:
  one call on the written values, no report, exit 0.
- An `initial` reading such an assign's output before its first delay now reads `z` on a net and `x`
  on a variable, where it read the value computed from the declared defaults; Icarus Verilog reads
  `z`, Verilator either (manual 006 §3.2). An assign whose arguments are all constants keeps its
  place before the processes, as Verilator runs it. A delayed assign held this way drives `x` until
  its first write.
- The native backend ends the run at the time a continuous assign's call reaches `$fatal`, as the
  other backends and both reference tools do; it ended one step later.
- Unchanged: an assign whose function is pure (no system task, no `$random`, no class handle) and
  every design without such an assign run as before. Still open (ROADMAP §2 🆕 AB, manual 006
  §3.1): an assign vitamin cannot evaluate once per input change (a `$random` or `$time` read, a
  class method through a handle, a delayed or multiply driven assign) is still re-evaluated on every
  settle pass, and at time 0 a chain of them is evaluated more often than before (a six-link
  `$random` chain: 42 calls, before 30, both tools 6), so a drawn `$random` value moves; a chain
  whose links share one vector or array net, a ring of such assigns, and a function that reads a
  net in its body rather than through an argument can still run on the undriven value first.

### Fixed — an imported name has one binding

- IEEE 1800-2017 §26.3: two wildcard imports offering one name make it ambiguous. Where one of
  the two was a constant wider than 64 bits or a package variable, vitamin bound the first
  package's: `import pa::*; import pb::*;` with `pa::P = 3` and a 65-bit `pb::P` printed `P=3`,
  where Icarus Verilog and sv2v refuse `P`. Written next to each other, the two imports now
  leave `P` unbound, `VITA-E3010` where it is used, as two ≤64-bit constants already did. Two
  wildcard imports in a package body are checked the same way (the second package's `P`
  answered).
- An explicit import wins the wildcard import in every expression. vitamin kept the losing
  wildcard's binding beside it, and different expressions read different ones:
  `import pa::*; import pb::P;` with a 65-bit `pb::P` printed the 65-bit value but chose
  `small` in `if (P > 65'd100)` and made `logic [P[3:0]:0]` 4 bits wide from `pa::P = 3`; it
  now chooses `big` and 10 bits, as Icarus Verilog and sv2v do. The same holds
  for an explicit variable import over a wildcard >64-bit constant, and for a module's explicit
  >64-bit import over a compilation-unit explicit import of the name.
- Now `VITA-E3009`, as Icarus Verilog and sv2v refuse them: an explicit import of a name the
  same scope declares as an enum label (`import pk::E1; typedef enum {E0, E1} e_t;`), and two
  explicit imports of one constant or variable name from two packages in one scope
  (`import pa::P; import pb::P;`). The same package imported twice, and a module import of a
  name the compilation unit also imports, stay legal.
- Unchanged: with an item of the scope between two wildcard imports, a reference between them
  keeps the first package's binding (§26.3). Still open (ROADMAP §2): a `genvar`, an enum label
  or a ≤64-bit explicit import named like a >64-bit constant still reads the wider value in
  some expressions; with an item between two wildcard imports, a reference after the second is
  not always refused; compilation-unit and module imports form one import scope; a string or
  real constant does not make a name ambiguous; a type or function name imported explicitly
  from two packages takes the second import.

### Fixed — a package routine's ranges and defaults name its own package's functions and constants

- IEEE 1800-2017 §13.4 / §26.3: a package function's or task's return, formal and local ranges, its
  formals' defaults and a constant call in its body name what the package declares. vitamin folded
  that text where the call was, so a module (or another package's routine) that declared a function or
  constant of the same name supplied it instead: in package `q`,
  `function automatic logic [f(2):0] h(...)` with `q`'s `f` returning 3 was 8 bits wide, not 4,
  when the caller declared its own `f` returning 7 (`h(1000)` printed `v=232`, where Icarus Verilog
  and Verilator print `v=8`).
  The package's own binding now answers wherever the text was folded at the call site: a
  constant-function call in a `localparam` or an override, a call at run time (framed or inlined),
  `$bits(q::h(...))`, the width and sign a call gives an untyped parameter, and a cast, replication
  or part-select width in a package routine's body.
- Unchanged: a design vitamin refused stays refused, so package routine text that names its own
  package's constant or function from a caller declaring nothing of that name is still
  `VITA-E3009` / `VITA-E3010`. Still open (ROADMAP §2): `$unit` routines, generate-scoped
  routines, an instance array's header pre-pass, a routine one package imports from another, and
  the local declarations of a static package task still resolve names where they are called or
  imported, not where they are declared.

### Added — the log says `unique` overlaps are not checked

- New code `I-PARSE-UNIQUE-OVERLAP-UNCHECKED` / `VITA-I2021` (Info). vitamin does not check a
  `unique` / `unique0` `case` or `if` for more than one match (IEEE 1800-2017 §12.4.2 /
  §12.5.3): the first match runs and nothing is reported, and a clean log read as "checked".
  Now one line says so, once per parse, at the first `unique` or `unique0` qualifier in source
  order, whether or not that statement is reached. `priority` (and vita's non-standard
  `priority0`) never prints it.
- Printed by `vita` and `vcmp`, never by `velab` or `vrun`. A run that stops in the parse
  stage (a preprocessor error, a lex or syntax error, or `no design units found in source`)
  does not print it; anything that fails later still does, including a duplicate design unit
  (`VITA-E2001`) and a design with no top module. It is counted under `notes=`, `-Werror` does not promote it, the exit code is unchanged, and
  `-Wno-I2021` drops it. Nothing else changes: stdout, VCD, artifacts and the `VITA-W4031`
  no-match report are as before.

### Fixed — a `unique if … else if` chain reports its no-match

- `unique if (a) … else if (b) …` with no final `else` now reports `VITA-W4031` when no
  condition is true, at the first `if`, as Verilator does; it reported nothing. This holds in
  procedural code outside a subroutine: `initial`, `always`, `always_ff`, `always_comb`,
  `always_latch`, `final` and the `fork` branches inside them. Only a bare `if` right after
  `else` (an attribute between them is ignored) continues the series; a `begin … end` block, a labelled statement, a delay, event or
  `wait` control, `;`, a `case`, an immediate `assert` or a qualified `unique` / `priority` /
  `unique0` / `priority0 if` after `else` ends it. `priority if` chains report the same way
  (IEEE 1800-2017 §12.4.2); `unique0` / `priority0` chains stay silent.
- Still silent where Verilator reports (manual 006 §1.4): a chain in any function or task
  body, and an outer series whose `else` is a qualified `if` (`unique if (a) … else unique0
  if (b) …`, which IEEE 1800-2017 Syntax 12-2 makes the series' final `else` statement). A
  continuous assign runs the function it calls once more at time 0, on `x`, before the
  `initial` that writes its inputs; that is now listed in manual 006 §3.1.

### Fixed — an `always_comb` / `always_latch` time-0 pass waits for its inputs

- IEEE 1800-2017 §9.2.2.2 runs an `always_comb` once at time zero "after all initial and always
  procedures have been started", and §9.2.2.3 gives `always_latch` the same rule. vitamin ran
  that pass in the first time-0 batch, beside the `initial` bodies, so it read whatever an
  `initial`, a continuous assign or a port connection had not written yet. Now the block is armed
  from the start, so a time-0 change of what it reads wakes it as any later change would. A block
  woken by the time-0 settle of continuous assigns and port connections runs after the first
  batch, one block at a time with the continuous assigns settled after each. The implicit pass
  itself runs once the time-0 Active region has drained, again one block at a time with a settle
  after each, before anything waiting on `#0` resumes and before nonblocking updates. A block
  woken but not yet run runs once, in its pass's place; a block that is running, suspended inside
  its body or stopped at `$finish` gets no extra pass.
- Gone where both reference tools are silent: `VITA-W4031` from a `unique` / `priority` arm, and
  the `VITA-E4003` an immediate `assert` raises, at time 0 on an input that was still `x` — in a
  block written before the `initial` that drives it, in a block fed through a continuous assign,
  and in a module instantiated with its inputs fed through ports, the testbench written first
  included. A design whose `assert` never really fails no longer exits 1, and a watcher no
  longer sees an `x` → `0` → `1` glitch at time 0 (a spurious `@(negedge y)`, an extra `@(y)`
  wake): the waveform shows `y` go from `x` to its value once.
- A block whose input changes at time 0 now runs twice at time 0 — once for the change, once for
  its implicit pass — as Icarus Verilog runs it (Verilator runs it once). A `$display` in it
  prints twice, a real `unique` miss there reports twice, and `run.json`'s `evals`
  (`--obs-procs`) counts both.
- A combinational UDP is no longer lowered to an `always_comb`: its table is evaluated once in
  the first time-0 batch and again on every input change, and every UDP design measured prints
  what it printed before. Under `--obs-procs`, `run.json` lists each combinational-UDP instance as two rows,
  `initial` and `always`, where it listed one `always_comb` row, as a sequential UDP already
  was.
- One shape still reports at time 0 where both tools are silent: a block written before the
  block that feeds it, when nothing but declaration initializers, constants or continuous
  assigns drive the chain (manual 006 §3.1). Where the reference tools disagree — a block with
  no time-0 input change read before its pass, the run count, the order of several blocks'
  passes — manual 006 §3.2 says which side vitamin takes.
- The artifact `format_version` is now 35. The artifact tagged a self-timed or inert `always`
  (no event control) like an `always_comb`, and a `.vu` carried a combinational UDP as an
  `always_comb`; this build would run both differently. A `.vu` or `.velab` written by an older
  build is refused at the header gate with `VITA-E9001` (exit 2) instead of being read; re-run
  `vcmp` / `velab`, or just `vita`. No simulation-IR shape changed.

### Added — `case (e) inside` (IEEE 1800-2017 §12.5.4)

- `case (v) inside 4'b1?00: …; [4'd1:4'd3]: …; default: …; endcase` runs. Each item is compared
  with the `inside` operator: a constant item's `x` / `z` / `?` bits are don't-cares, a range is
  `lo <= v && v <= hi`, the first item answering `1'b1` takes its arm and an `x` answer is no
  match. The case expression is evaluated once, before the items, in module code, functions,
  tasks and class methods; `unique` / `unique0` / `priority` behave as for `case`, including the
  `VITA-W4031` no-match report. It was three cascading parse errors.
- Refused (`VITA-E3009`, one message per statement naming the reason) instead of three parse
  errors, where the reference tools' sizing rules disagree or no tool runs the shape: mixed
  signedness under a signed case expression, a narrow signed item under an unsigned one, an
  operator narrower than the widest operand, a fill literal, a `$` bound, `real`, a class handle
  or `null`, a `string` range, a value item whose `x` / `z` bits exist only at run time, a call in
  an item, a call returning a signed type or a string as the case expression, and a call as the
  case expression inside a class method. Manual 006 §2.12 lists them with the reason for each.
- A design that declares a name `inside` (legal IEEE 1364) keeps its plain `case` labels:
  `inside:` and `inside, 4'd9:` after `case (x)`, and every `casez` / `casex` label, parse as
  before. In a design that uses `inside` as a name anywhere (any file, escaped `\inside`
  included), every `case … inside` is refused (`VITA-E3009`, naming the first such use),
  because `case (x) inside[2:1]:` or `inside(3):` could also be a plain label reading it;
  rename the name.

### Fixed — `inside` compares an element with `x` / `z` bits by `==?`

- `v inside {4'b1?00}` with `v = 4'b1100` is now `1`, so `if (v inside {4'b1?00})` takes the then
  branch. IEEE 1800-2017 §11.4.13 compares an integral element with `==?`: the element's `x` / `z`
  / `?` bits are don't-cares, the left operand's are not. It was `x` at exit 0 with no diagnostic.
  This holds in procedural code, continuous assigns, functions, tasks, class methods and assertions;
  an element without `x` / `z` bits compares exactly as before.
- `==?` / `!=?` extend the pattern by §11.4.5: by sign when both operands are signed, with an `x` /
  `z` sign bit extending as a don't-care and the left operand's own operators evaluated signed; an
  unsized pattern whose leftmost digit is `x` / `z` (`'bx1`) pads with don't-cares (§5.7.1). Each
  of these zero-extended before.
- Refused (`VITA-E3009`) instead of a silent wrong value: an `inside` element that builds an `x` /
  `z` literal into a larger expression (`{2'b1?, 2'b00}`, `~4'b0?11`).
- Unchanged, and documented in manual 006 §3.1: an element whose `x` / `z` bits exist only at run
  time is still compared with `==`, and a constant expression (a parameter, a generate condition, a
  range bound) keeps its earlier `inside` / `==?` behaviour.

### Changed — a known out-of-range array index is a warning, not an error

- `i = 9; o = mem[i];` on `reg [7:0] mem [0:3]` still reads `x` (a write is still dropped), as
  IEEE 1364-2005 §5.2.1 defines and Icarus Verilog prints, and still reports
  `E-RUN-RANGE` (`VITA-E4002`), but as a warning: the run exits 0. It was an error, so a correct
  design exited 1 — the corpus row `aes` printed the right digest and exited 1. The code, its
  message, the eight-report cap and its separate budget from the unknown-index `VITA-W4029` are
  unchanged. `-Werror=E-RUN-RANGE` restores the old exit status; `-Wno-E-RUN-RANGE` now
  suppresses it.

### Added — a null argument in `$display` and its family

- `$display("dpram: RMW cycle enabled.",);`, `$display("A",,"B");` — an empty argument of
  `$display`, `$write`, `$strobe`, `$monitor` (and their `b` / `h` / `o` forms), or of
  `$fdisplay`, `$fwrite`, `$fstrobe`, `$fmonitor` after the file descriptor, now prints what
  Icarus Verilog and Verilator print: a single space (IEEE 1364-2005 §17.1.1), read as the string
  `" "` by a format specifier (`%d` of it is ` 32`). It was a parse error (E2002). A null file
  descriptor and a null argument of any other task stay refused.
- darkriscv with upstream's `__RMW_CYCLE__` option now runs, core and full SoC, to Icarus
  Verilog's digests.

### Added — an assignment pattern as an arm of `?:` on a packed-struct target; `ibex` runs

- `e = c ? P : '{irq_ext: 1'b0, irq_int: 1'b1, lower_cause: cause};` — a keyed, positional or
  `default:` pattern as an arm of `?:` (at any depth, or inside parentheses) whose target is a
  whole packed-struct variable or ANSI port is now typed by the target (IEEE 1800-2017 §10.8), in
  `=`, `<=` and a continuous `assign`, and prints what Verilator and sv2v → Icarus Verilog print.
  It was refused (E3009). The members are the ones of the type the target was declared with.
- Still refused: the same arm under `force`, inside a function, task or class method, into an
  array element, member, packed array or block-local, for a struct with a nested struct member or
  mixed 2-state / 4-state members, and in any design with an `inout` port.
- The workload corpus is 11/11: lowRISC `ibex` (30k lines of SystemVerilog) runs to Verilator's
  digest at both sizes.

### Fixed — a wildcard import no longer rebinds a type the importing scope declares itself

- `typedef struct packed { logic [5:0] a; logic [1:0] b; } st; import p::*; st s2;` in a module
  whose compilation unit also declared an `st` gave `s2` the package's type (`'{a: 6'h1, b: 2'h2}`
  printed `102`, `$bits` 12); it now keeps the module's own (`06`, 8), as Verilator and Icarus
  Verilog do (IEEE 1800 §26.3). The same held at the compilation-unit scope (a unit `typedef st`
  then a unit `import p::*;`), in a package (whose `q2::st` then carried the package's type out),
  interface or program body, in a generate block, for a type parameter and for an explicit
  `import q::st;` written before the wildcard — also when the explicit import is a value (after
  `import p::W;` of a package `parameter int W`, a later `import q::*;` made `$bits(W)` read q's
  type `W`); and a package type of another kind no longer lands beside the scope's own (a local
  struct beside a package union named alike had its keyed pattern refused).
- A wildcard import no longer offers a type the package only imported itself (a package does not
  re-export): with `import base::*` inside `p`, a module's `import p::*` wrote base's layout under
  a unit `typedef st`.
- Still open (docs/PROBE_CATALOG.md): a container's wildcard import over a type the compilation
  unit imported, a generate block's repeated import over the module's own type name, a
  replacement that keeps the replaced binding's entries of another kind, a declaration that
  shadows a same-named type of another kind where either one is an unpacked struct, and a module
  value (a `localparam`, an imported parameter) named like a compilation-unit type, which `$bits`
  and a cast still read as the type.

### Added — a whole-array continuous copy of typedef elements

- `assign dst = src;` between unpacked arrays whose element type is a typedef — a packed struct
  or union, or a vector or packed-array alias, as `pmp_cfg_t unused [4]; assign unused = cfg;`
  — now runs one element at a time, as the same copy of an inline element type did since
  §4.5.566. The element may be copied to or from any integral type of the same width, state and
  signedness (IEEE 1800 §6.22.2). It stays `E3009` for an enum element, a type holding an
  `enum bit [N]` part or a 2-state member beside a 4-state one, a bound not written as an integer
  literal (a name or a `$bits(T)` is read where the parser folds it), and a pattern into a
  typedef element. Values match Verilator and Icarus Verilog, or sv2v → Icarus Verilog where
  iverilog aborts. The corpus row `ibex` goes from 3 elaboration errors to 1.

### Added — a positional `'{…}` value for a multi-dimensional packed parameter

- `parameter logic [15:0][3:0] P = '{4'hF, 4'hA, …};` now elaborates: the items are the elements
  of the first dimension, the left bound's first (the highest bits in either direction), each
  sized to its element as an assignment would size it, a nested positional pattern giving its
  element's value. It was `E3009` (`package parameter `P` value is not a foldable constant` /
  `parameter `P` value is not a constant`) in every scope. Values match Verilator and, where it
  can read them, sv2v → Icarus Verilog. The corpus row `ibex` goes from 5 elaboration errors
  to 3.
- Only literal items are read: a sized literal, an unsized one below 2^31 with no `x`/`z`, `-`
  on an unsized decimal, a fill, or a nested positional pattern of them. An item that names a
  constant, computes, casts, calls, or is a string or a real, a keyed pattern, a dimension
  bound that is not a literal, a `bit` element and a wrong item count keep `E3009` (ROADMAP §3.b
  `md-param-pattern-residue`).

### Added — a string literal in a top-level generate-`if` condition

- `localparam int UseDsp = "no";` then `if (UseDsp == "yes") … else …` now elaborates: the string
  literal is its IEEE 1800 §5.9 value, eight bits per character with the first character most
  significant, and the condition is folded like any sized comparison (`"no"` is `16'h6e6f`, the
  empty literal one NUL byte). It was `E3010` (`generate-if condition is not a constant: a string
  literal has no integral constant value`). Values match Verilator and Icarus Verilog. The corpus
  row `ibex` goes from 7 elaboration errors to 5.
- Read only where the condition's names cannot resolve to another object: an `if` written at the
  module's top level whose every name is a parameter declared once in the module, outside every
  `generate` region and block, as an `int`, an `integer` or a type with a packed range. A nested
  generate-`if`, every generate-`for` condition, a generate-`case` scrutinee, a `string`, untyped,
  `real` or `time` parameter, a genvar, an imported name and a literal with an escape outside
  Table 5-1 (`"\r"`) keep `E3010`; at the top level the message names the parameter or escape it
  does not read (ROADMAP §3.b `string-literal-condition-residue`).

### Added — `'{default: v}` on a whole packed variable or net

- `assign v = '{default: '0};`, `w = '{default: s};` and `logic [1:0][3:0] m = '{default: 4'hA};`
  now run in continuous and procedural assignments (blocking, non-blocking, procedural `assign`,
  `force`) and in declaration initializers. Every element of the first packed dimension takes `v`
  as an assignment to that element: a bit of `logic [3:0]` takes `v`'s low bit, an element of
  `logic [1:0][3:0]` or of an array of packed structs takes `v` sized to the element (sign-extended
  when `v` is signed). They were `E3009` (`a keyed assignment pattern … is supported for a
  packed-struct target … and as '{default: v} on an unpacked array`). Values match Verilator and
  sv2v → Icarus Verilog. The corpus row `ibex` goes from 12 elaboration errors to 7.
- Lowered when the target's first packed dimension is written in its own declaration and `v` is
  built from literals, numeric or string-valued constants and plain packed variables. Everything
  else keeps `E3009`: a first dimension a typedef supplies, a part-select, concatenation or
  element target, a parameter value, two same-named block-locals sharing one net, and a `v` that
  calls a function (Verilator evaluates it once per element, Icarus once), is real, a string
  variable, a class handle or a hierarchical reference (ROADMAP §3.b `packed-default-residue`).

### Added — a whole unpacked array as the target of a continuous `assign`

- `assign a = b;` (an array of the same shape and element type), `assign a = '{e0, e1, …};`
  and `assign a = '{default: v};` on a fixed-size unpacked array now run, one element at a
  time: position pairs with position (`[0:3]` from `[3:0]` takes the leftmost first), and each
  item is sized as an assignment to its element. They were `E3009` (`a whole unpacked array
  cannot be the write target in this context`). Values match Verilator and Icarus Verilog.
- Lowered when the `assign` is the array's only writer and the element type is written in the
  array's own declaration (`logic [7:0] a [4]`). With another writer — a procedural or
  clocking-block write, a second `assign`, an output or `inout` port, `$readmem*`, a task
  output — or an element type from a typedef, an enum or a struct, a net delay, a 1-bit or
  2-state/4-state mixed copy, the `assign` keeps its `E3009`.
- The workload corpus's `ibex` row moves from 30 elaboration errors to 12.

### Added — enum labels of a `typedef enum` inside a generate block

- A `typedef enum` written directly in a generate block (a `for`, `if` or `case` body, or a
  labelled block) declares its labels in that block: a read, a generate-if condition, a
  child's parameter override, a routine of the block and each loop iteration see them, at
  the base's width and sign. They were undeclared (`E3010`), and a label named like an outer
  constant or net read the outer object instead. Values match Verilator and, where it runs,
  sv2v → Icarus Verilog (Icarus itself cannot bind such a label).
- Carried when the base and the label values are literals, nothing above the typedef in its
  block reads a label, and no other declaration of the block takes a label's name. Any other
  generate-block typedef keeps its labels undeclared, as before.
- The workload corpus's `ibex` row moves from 42 elaboration errors to 30.

### Fixed — enum labels, `.name()` and begin-less generate branches in the parser

- `.name()` on a variable answers from its own enum type when two types share a name in one
  module (sibling generate blocks, a block's type shadowing the module's): it printed the
  first type's label.
- An enum label now hides an outer constant, multi-dimensional packed parameter or struct
  variable of its name in the parser's parse-time folds, as any declaration does: a
  generate-array index or a package typedef's bound read the outer value.
- A generate `if` / `else` / `for` / `case` body written without `begin … end` is a scope
  to the parser too: what a declaration there hid stayed hidden for the rest of the module.

### Added — functions returning a multi-dimensional packed type

- `function t f(…)` where `typedef logic [N-1:0][W-1:0] t`, the inline
  `function logic [A-1:0][B-1:0] f` and the implicit `function [1:0][3:0] f` are accepted;
  they were a parse error. The value, and the return variable written as a whole or by
  element inside the body, match Verilator and, where it runs, Icarus Verilog — across
  signed, 2-state, ascending, package, class, interface and generate-block functions.
- Three spellings stay loud in v1: a select or `$size`-family query on the return variable
  when a dimension bound is a name rather than a decimal literal; a runtime or out-of-range
  index into an inner dimension there, or an operator in the first index; and a select
  written directly on a call of such a function (`f(x)[1]`, a non-standard spelling that
  Icarus Verilog rejects), including through a `let` or `?:`.
- The workload corpus's `ibex` row now fails at elaboration (42 errors in five classes)
  instead of at parse; `corpus-runner` grades it `known-gap` on the new first error.

### Added — `ibex`, the workload corpus's first SystemVerilog design (refused today)

- The corpus has an eleventh row: lowRISC's Ibex RV32 core (30,272 lines of SystemVerilog,
  Apache-2.0) running an RV32IM loop from a testbench memory, pinned at `DIGEST=13b2ddfcd551ba2f`.
  Icarus Verilog 13 cannot parse it, so the digest is Verilator's. It is admitted because it
  does not move when Verilator randomises every uninitialised bit (66 runs), sv2v converted
  and run under Icarus Verilog (4-state) prints the same digest, and eight small mutations of
  the core move it. `corpus-runner run` grades the row `known-gap` and reports
  `coverage: 10/11`: vita stops at a parse error in `prim_lfsr.sv`, and behind it elaboration
  reports 42 errors in five classes. Recipe and measurements: `bench/ibex/RUN.md`.
- The corpus contract admits Verilator as the oracle of a SystemVerilog design Icarus Verilog
  cannot parse only under that x-invariance check, and a manifest test holds such a row to
  recording it.

### Fixed — a package function's own constant keeps its declared type in a constant

- `localparam [31:0] K = g();` where the package function `g` returns the package's
  `localparam [15:0] C = 16'h0123` folded `K` to `23` when the calling module also declared a
  `localparam [7:0] C`; the package constant's width and sign came from the module's parameter. It
  now folds `123`, as both reference tools do, and a signed package constant keeps its sign
  (`return S;` over `signed [7:0] S = -3` is `fffffffd`, was `0000000d`).
- Still open: a select or a concatenation of the package constant in the same function, and the
  run-time lanes' selects of it next to a same-named parameter of the caller (ROADMAP §2).

### Fixed — selects of a parameter wider than 64 bits through a package or a hierarchical path

- `pk::P[15:8]` over a package `localparam logic [79:8] P = 72'h616263646566676869` in a constant
  (a `localparam`, a range bound, a generate condition) read the stored bits by position (`68`); it
  now reads the declared bits (`69`), as both reference tools do. A package constant declared wider
  than 64 bits whose value fits in 64 bits has a constant select too (`pk::K[31:24]`).
- `u.P[15:8]` of a child's parameter wider than 64 bits reads the declared bits (was `68`, and `xx`
  for `u.P[79:72]`).
- An instance array no longer leaks its child's header parameters into the parent (`dut.P` read the
  child's value).
- An override of a `parameter signed [127:0]` whose value has bit 63 set but is positive
  (`128'h0000_0000_0000_0000_8000_0000_0000_0000`) binds that value, not its sign extension.
- Still open: a bare-name select of a parameter wider than 64 bits in its own module (ROADMAP §2).

### Fixed — a fill override types an untyped parameter

- `#(.P('1))` (or `-G P='1`) onto an untyped `parameter P = 5` bound one bit, but a size cast read the
  parameter as if the override had no type: `64'(-P)` was `0000000000000001`; it is now all ones, as
  both reference tools give.

### Fixed — an override's own type types an untyped parameter

- `#(.P(X))` with `localparam real X = 5` onto an untyped `parameter P = 3` bound the integer 5
  (`P/4` was 1); it now binds the real 5.0 (1.25), as both reference tools do (IEEE 1800 §6.20.2),
  on every override spelling. A real override's value is its real result: `#(.R(X / 2))` bound 2.0
  where the tools bind 2.5.
- An integral override of an untyped `parameter R = 2.5` that is a cast or a comparison
  (`#(.R(int'(2.5)))`, `#(.R(X > 1))`) now makes `R` an integer, and the same overrides give an
  untyped integral parameter their own width (`#(.P(byte'(100)))` is 8 bits, was 32).
- `-G U=100` onto `parameter U = 4'd3` bound 4 bits (the value 4); a `-G` decimal is a 32-bit signed
  integer.
- A real constant expression reads a name's innermost binding (`localparam real R = N + X` under a
  generate block's integral `N` was 7.5, now 8.0), and a genvar hides an outer `real` of its name.
- `$realtobits` of an integral argument is the bits of its real value (`$realtobits(5)` was
  `0000000000000005`, now `4014000000000000`), with an x/z bit read as 0.

### Fixed — an override over an array-parameter element, and a fill in a wide override, take their own type

- `#(.P(~A[0][3:0]))` onto an untyped `parameter P = 0`, with `A` an unpacked array parameter,
  bound the default literal's 32 signed bits (`fffffffa`); it now binds the expression's own
  type, 4 bits `a` (IEEE 1800 §6.20.2), as verilator does. Every operator over an element
  (`A[0] + A[1]`, `SA[0] >>> 1`, `A[1][3:0] * 4'd2`, a package array's element) is sized by the
  element's declared width.
- `#(.P(~128'd0 | '1))` bound `ffffffff` at 32 bits; a fill in an override wider than 64 bits now
  takes the width of the rest of the expression (128 ones), as in both reference tools, on an
  untyped and on a declared target.

### Fixed — a narrow declared parameter folds at its declared width

- A parameter declared 64 bits or narrower folded its initializer in an unlimited integer walk,
  which kept a narrow signed operand sign-extended and never wrapped at the expression's width:
  `localparam logic signed [7:0] NM = -8'sd2; localparam logic [63:0] X = NM ^ 64'h0;` was
  `ff…fe` (both reference tools `0…0fe`), `(P + 8'd100) % 8'd7` over `P = 200` was 6 (2), and
  `N % 64'd10` over a signed 64-bit `-5` was 18446744073709551611 (1). An initializer that names
  another constant, or has an operand wider than 64 bits, now folds with its expression width and
  sign decided over the whole tree, in a module, a header, a generate block, a package and an
  interface alike.
- A comparison of a signed operand against an unsigned one in a constant (`(P >>> 60) > 64'd100`
  over a signed `P = -100`) treats the signed side as unsigned before its operators run, as the
  language requires; at 128 bits it answered the signed reading.

### Fixed — a parameter's declared type is the context its value converts into

- A typed or ranged parameter with a string-literal default kept the string's own width:
  `localparam logic [15:0] A = "a";` was 8 bits `61` and `logic [7:0] D = "ab"` 16 bits `6162`.
  It is now the string's bytes at the declared width (`0061`, `62`), as in both reference tools,
  in every scope (module header and body, generate block, package, interface). A string override
  of such a parameter converts the same way, on every channel (`#()`, positional, `defparam`,
  `-G`), including a forwarded string parameter, which positionally used to bind the declared
  default instead. A string operand in a declared-width initializer (`"a" + 1`) now folds.
- A typed parameter with a real-literal default was bound as a `real`: `localparam int X = 2.6;`
  read 2.6 in real contexts with `$bits` 64, and `logic [7:0] X = 1e3` was 1000. It now converts at
  the declaration (3 at 32 bits, 232 at 8 bits). An untyped `parameter R = 2.5` given a sized or
  literal integral override becomes integral, and an untyped parameter whose initializer has a real
  result (`X = R0 * 2`) is refused rather than rounded.
- A `real` or `realtime` parameter reads a fill override as one bit (`#(.R('1))` is 1.0, was
  4294967295.0) and a string as its integral value (`"a"` is 97.0).
- A typed parameter holding a file name (`parameter [8*16-1:0] F = "k.hex"`) opens `k.hex` in
  `$readmemh`, `$writememh` and `$fopen`; the padding NUL bytes are dropped.
- A generate `case` compares its scrutinee and labels as case equality: a string label matches the
  scrutinee's value (`"ab"` matches `16'h6162`), a signed `-1` matches `16'hffff`, and a 32-bit
  `-1` no longer matches a 64-bit all-ones label.
- An interface's real parameter read hierarchically (`i.R`) shows its override, not its default.

### Added — a level event control on a constant select of a net

- `always @(n[0])`, `@(n[3:2])`, `@(n[I+:2])`, `@(a[1])`, `@(a[1][0])` and a packed struct member
  (`@(s.f)`) were `VITA-E3009`. They now run, in the header and in-body lanes, beside other terms,
  in task bodies and generate blocks, and on a hierarchical or interface-port base: the process
  wakes only when the selected bits change, as in both reference tools. A variable index
  (`@(n[i])`) and a select of an automatic local or a dynamic-storage element stay `VITA-E3009`,
  with a message that says why.

### Fixed — a primitive cast is the context of its operand

- `int'(u4 * u4)` with `u4 = 10` was the 4-bit product `00000004`; it is now 100 (`00000064`), as
  in both oracles. A cast to `int`, `shortint`, `byte`, `longint`, `integer` or `time` returns what
  a variable of that type holds after being assigned the operand, so a context-determined
  operation inside it (`+ - * / % ** << >>`, bitwise, unary `-` and `~`, `?:`) runs at the type's
  width: `int'(-u4)` is `fffffff6`, `longint'(u8*u8*u8*u8*u8)` keeps its high bits. A real-domain
  operand still converts (`int'(r * 2)`, `int'(u4 * 2.0)`).

### Fixed — a deferred assertion's action does what its task does

- `assert #0 (c) else $finish;` printed an empty line when it matured and the run went on to its
  next `$finish`; `$stop` did the same, and `$finish(0)` printed `0`. A matured `$finish` now ends
  the run in that time step (after the step's other reports) and a matured `$stop` stops it.
- `$fdisplay` / `$fwrite` / `$fstrobe` as the action printed the descriptor as a number on stdout
  and wrote nothing to the file. They now write to their descriptor, read with the text when the
  assertion is reached.
- An action of two or more tasks (`else begin $display("A"); $display("B"); end`) kept only the
  last one. Every task of the taken arm now matures, in order.
- Any other action — `q.push_back(7)`, `$sformat`, `$readmemh`, `new[]`, `$cast`, a string or
  array method, `$monitor`, or a static task whose body did any of these — printed its arguments
  and dropped its effect. It now runs when the assertion is reached, as a user task call already
  did, and `VITA-W3056` says so.

### Fixed — a real bound to an inline formal wider than 128 bits keeps its high bits

- A static function's `input reg [191:0] x` bound to `1e40` held only the low 128 bits of the
  rounded integer (`00000000000000006329f1c35ca5…`, both oracles `000000000000001d6329f1c35ca5…`),
  and a 129-bit formal bound to exactly 2^127 was `1800…` (both `0800…`). The real-to-integer
  conversion node now converts at its context's width when that is wider than 128 bits.

### Fixed — a real stored into a string converts by one rule on every store and backend

- `string s; s = 16706.0;` stored the IEEE-754 bytes on the native backend and a one-bit value on
  the others; a string function's return, a task's `output string` and a string formal bound to a
  real stored the IEEE bytes everywhere (a static task's formal was empty on the engine and the
  VM). Every string store now converts a real to a 64-bit signed integer (§6.12.2, rounded) and then
  takes §6.16's bytes — the rule a string queue element already used: 16706.0 is "AB", 65.4 is "A",
  −1.5 is the eight bytes of −2.

### Fixed — a delayed continuous assign reads a queue, dynamic array, string or associative array on the native backend

- `assign #0 n = q.size();` read x at every hop on the default (native) backend where the
  interpreter and verilator read the size, `s.len()` read 0, and `assign #(q.size()) n = a;`
  fired with no delay. The delayed right side, a runtime delay and a dynamic left-side index are
  now read through the same heap routing the undelayed settle uses.

### Fixed — a continuous assign that reads the time is re-evaluated only when an operand changes

- `wire [31:0] w1 = int'($realtime * 1.5);` was re-evaluated at every time step (`00000002` at 1,
  `0000000f` at 10) where both oracles keep the time-0 value, and `wire [63:0] w = $time + a;`
  read the time of every step instead of the time `a` changed (IEEE 1800 §10.3.2: the assign
  is evaluated when an operand changes, and time advancing is no event). A `$time` /
  `$stime` / `$realtime` read no longer marks the assign for re-evaluation on every settle,
  and neither do the one-operand conversions (`$signed`, `$rtoi`, `int'(real)`, …), in the
  assign itself or in a function it calls. The same change makes darkriscv's simulation 42 %
  faster: its ALU result assign wraps a shift in `$signed(…)` and re-ran on every settle.

### Fixed — an override binds its own type on every channel and operand shape

- A `defparam` refused every value the 64-bit fold declines — a literal wider than 64 bits,
  `$signed(…)` / `$unsigned(…)`, a string — while the `#()` spelling of the same value bound
  it. The defparam record now carries the wide and string channels too; a value carrying an
  x or z bit is still refused.
- An operator-topped override over a SELECT of a declared-width parameter took the default
  literal's type: `#(.P(~W8[3:0]))` onto an untyped `parameter P = 5` bound 32 signed bits
  `fffffffa` where both oracles bind 4 bits `a`.
- Every overridden untyped parameter was treated as a guessed type, so its size casts took a
  path that computes at 32 bits: `64'(-P)` over `#(.P(32'hF0F0F0F0))` was `000000000f0f0f10`
  (both oracles `ffffffff0f0f0f10`). An override a channel typed is no longer a guess, except a
  signed one onto a declaration without a `signed` keyword (the `unsigned` keyword is not
  visible to the binder yet).
- `#(.P(A[0][3:0]))` (a select of an array-parameter element) onto an untyped parameter was
  E3009 while the `defparam` spelling bound it; it binds 4 bits now (verilator's answer).

### Fixed — a ≤64-bit operator-topped override over a wide self-determined sub-node binds its own width

- `#(.P(8'd1 << 128'd2))`, `#(.P(~(128'd1 != 128'd0)))`, `#(.P((-8'sd8) >>> 128'sd1))`,
  `#(.P(8'd2 ** 128'd3))`, `#(.P(128'd0 ? 8'd1 : 8'd2))` onto an untyped `parameter P = 1`
  bound 32 bits (the default literal's) where both oracles bind the expression's own 8 / 1
  bits: the operator channel's i64 fence refused a >64-bit node anywhere in the tree, even in
  a self-determined position whose width never enters the context. The fence now walks the
  context-determined operands only; `defparam`, positional and interface overrides take the
  same helper. A comparison whose operand the i64 lane cannot hold folds through the wide
  domain from the plain walk (`8'd3 + (128'h1_0000_0000_0000_0000 > 128'd1)` is 4 as an
  override, was E3009), and a shift count past 64 bits is read unsigned from the wide domain.

### Fixed — a definite operator over an x/z operand folds in a constant context

- A reduction, `!`, `&&` / `||`, `===` / `!==`, an unambiguous `==` / `!=` and a ternary
  condition with one x or z bit in an operand declined in the wide constant fold, so a range
  bound `wire [(&4'b110x)+2:0]` was ONE bit at exit 0 (both oracles 3) and a `localparam`, an
  override and a `generate if` holding the same text were E3009 where both oracles print the
  value. IEEE decides them regardless of the unknown bits (a known 0 decides `&`, a known 1
  decides `|` and a truth, `===` compares the four states, `==` is x only when the relation is
  ambiguous); 119 two-oracle cells fold now. An answer that IS x is carried as an x bit so a
  definite operator above it still folds, and stays loud at every binder that has no unknown
  plane (a `localparam`, an override); the override lane declines an x bit out of an operator
  rather than bind it as 0.
- An unsigned value with an unknown top bit is zero-extended to a wider declaration or cast
  (`localparam logic [127:0] Z = 4'bz001;` is `0…0z` in both oracles; the extension replicated
  the z).

### Fixed — the product-shape build (`--no-default-features`) compiles again

- `sim-engine`: the `std::rc::Rc` import of `state/mod.rs` was gated on the `oracle` feature while `SimState::change_seq` (added with the change-sequence work) is `Rc<Cell<u64>>` unconditionally; the no-oracle CI job failed at `cargo build -p cli -p sim-engine --no-default-features` (E0412). The import is now unconditional.

### Fixed — a wide constant expression is evaluated at one sign, the region's

- **A `localparam` or `parameter` initializer of 65 bits or more now applies IEEE 1800 §11.8.2 the
  way Icarus Verilog and Verilator do: the expression's width and sign are decided over the whole
  expression first, and every operand is extended at that sign before its operator runs.** A signed
  narrow operand inside an unsigned expression is zero-extended: with `localparam logic signed [7:0]
  S8 = -8'sd3;`, `localparam logic [127:0] L = ~S8 + 128'd0;` is `ff…f02` (was `0…02`), `(S8 >>> 1)
  + 128'd0` is `0…07e` (was `ff…fe`), `(8'sh80 * 8'sd1) + 128'd0` is `0…080`, `(-8'sd8) / 8'sd2 +
  128'd0` divides unsigned (`7ff…fc`). An operator inside a cast, a concatenation part or a
  `$signed` / `$unsigned` argument is computed at that inner expression's width:
  `$signed(~8'd1 + 128'd0)` is `ff…fe` (was `0…0fe`), `{~8'd1 + 120'd0} + 128'd0` is `00ff…fe`.
  The operands of `== != < <= > >=` are sized to the larger side and signed only if both are:
  `(~8'd1 == 16'hFFFE)` is true. A declaration of 64 bits or less still folds through the integer
  walk (ROADMAP §2 rows 14 / 30).
- **A parameter override whose value is an operator expression wider than 64 bits binds at its own
  width whatever the signs and positions inside it**: `sub #(.P(S8 + 128'd0))` binds 128 bits
  `0…0fd` (was 32 bits `fffffffd`), `#(.P($signed(128'd1 + 128'd2) + 128'sd0))` binds `0…03` (was
  `E3009`), `#(.P(W + 1))` over a 128-bit `W` binds 128 bits (was `E3009`).

### Fixed — processes due at one time resume in the order they were scheduled

- **Several processes that become runnable at the same simulation time now resume in the order
  their delays, `#0`s and fork arms were scheduled, as Icarus Verilog and Verilator do**, instead
  of in declaration order: `initial begin #5; #5 $display("A"); end` declared before
  `initial #10 $display("B");` prints `B` then `A` (was `A` then `B`); `#0` resumes run in the
  order the `#0` statements executed; a fork's arms run right after the forking body yields, so an
  arm's `#10` is scheduled before a sibling process's, and a parent resumed by `join` runs before the
  wake its last child's write caused (`fork #1 clk=1; #2 clk=0; #3 clk=1; join $display(ticks)`
  prints `ticks=1`, was 2). The common testbench — a clock generator declared first, stimulus
  resuming from `#15` in the edge's own time step — now runs the stimulus first. Processes woken by
  one event still run in declaration order among themselves, after every delay resume already due
  at that time. Both backends; no artifact format change.
- **`$monitor` prints before the `$strobe`s of the same time step**, on stdout and on the
  `$fmonitor` / `$fstrobe` file lane, as both tools do (`10 M v=3` then `10 S v=3`; the strobes
  printed first before).

### Fixed — a real stored into a class field or a container element converts at the destination's width

- **A real assigned to a class field, a queue, dynamic-array or associative-array element, or
  pushed / inserted into a queue takes the IEEE 1800 §6.12.2 conversion at the destination's own
  width and sign**: `longint f; c.f = -2.5` read `00000000fffffffd` on the interpreter (converted
  at 32 bits and zero-extended) and the IEEE-754 word `c004000000000000` on the native backend,
  `int q[$]; q.push_back(300.5)` stored `4072c80000000000` on every backend, and every element
  store did on the native backend, where Icarus Verilog and Verilator store `fffffffffffffffd`
  and `0000012d`. A `[129:0]` field or element of `1.0e40` is the exact low bits
  (`16329f1c35ca50000…`), `±inf` and NaN store 0, an unsigned element of a negative real wraps,
  as for a plain variable since the previous release. A part-select of a dynamic-array element
  (`dy[0][15:0] = -70000.4`) converts before it slices (the native backend sliced the IEEE-754
  word), and a real stored into a `string` element is an integer first and then its bytes
  (`sq.push_back(97.2)` is `"a"`, as Verilator folds it). All three backends.

### Fixed — a zero-delay continuous assign delivers its update in its own time step

- **A `#0` continuous assign, net-declaration delay or gate delay no longer lands after the
  Postponed region of its time step**: `always @(u) begin $display(r); #0 $display(r); … end`
  on `assign #0 r = u` printed the old value at every `#0` hop and `$strobe` printed it too,
  where Icarus Verilog and Verilator both read the new value from the first or second hop; a
  runtime delay evaluating to 0 (`int dz = 0; assign #(dz) y = a;`), the zero side of
  `#(0, 9)`, `wire #0 r = u` and `buf #0` lagged the same way. The update is now an
  Inactive-region event (IEEE 1800 §4.4.2.3): it lands at the next `#0` promotion, before the
  promoted processes run, and everything it wakes runs in that batch. A zero-delay oscillator
  (`assign #0 a = ~a` once enabled) now stops at the delta limit instead of spinning forever.
- **At time 0 a zero-delay driver is settled before any process runs**: `assign #0 w = 1'b1;`
  read `x` in a first-batch `$display` and posedged at 0 (both tools read 1 and print only the
  level line); it now lands inside the time-0 settle like an undelayed driver, and a `#0` copy of
  an initialised variable makes no time-0 event, as its undelayed twin does.
- **A zero rise given by a parameter keeps its distinct fall**: `assign #(ZP, 9) y = a;` with
  `parameter ZP = 0` fell immediately (both tools and the literal `#(0, 9)` fall at +9); it now
  carries the fall. On a net with two drivers the parameter spelling keeps its old no-delay
  shape (ROADMAP §2). All three backends.
- Recorded in ROADMAP §2: a delayed assign whose rhs reads a queue, string or dynamic array is
  x on the native backend (pre-existing); a runtime delay whose delay net is itself driven by a
  `#0` assign lands at time 0.

### Fixed — a level wait sees only the changes made after it armed

- **A static level block that ran in an Active batch and re-armed no longer fires again on a
  write an earlier process of the same batch made**: `always @(a) s = 0;` beside `always @(s)
  …` with one batch writing `a` and `s` printed two lines where Icarus Verilog and Verilator
  print one. Every value change now carries a sequence number, a level waiter records it when
  it arms, and only a later change wakes it. An in-body `@(sig)` / `@*` follows the same rule
  instead of comparing the net with its arm-time value, so a glitch back to that value (`a = 1;
  a = 0;`) now wakes it (Icarus Verilog does), and a queue, string or dynamic-array change
  counts from the moment it is made: `q.push_back(1)` before an `@* n = q.size();` in the same
  batch is not its event, one after it is (it woke nothing before). Time-0 rules are unchanged:
  the settle's changes reach a waiter armed at 0, an initializer is no event. All three
  backends.
- Not changed, recorded in ROADMAP §2 with its prerequisite: an in-body `@(posedge x)` armed in
  a batch still fires on an edge made earlier in that batch (`initial #5 r = 1;` before
  `initial begin #5 @(posedge r); $display("late"); end` prints `late 5`; both tools nothing).
  The after-the-arm rule was built and reviewed for it and reverted: both tools resume the
  processes due at one time in the order their delays were scheduled, vitamin in declaration
  order, and under the rule the common testbench (a clock generator declared first, stimulus
  arming `@(posedge clk)` after `#15`) shifted by a cycle.

### Fixed — a real converts to an integer exactly at every width

- **An out-of-range real no longer saturates when it is stored, cast or bound into an integral
  target**: `real rv = 1.0e40; byte b = rv;` stored `ff`, `int'(rv)` printed `ffffffff`,
  `longint'(rv)` `ffffffff00000000`, a `[191:0]` target held `…7fff…` and a negative value the
  mirror image, where Icarus Verilog and Verilator store the low bits of the exact rounded integer
  (`00`, `00000000`, `0000000000000000`, `…1d6329f1c35ca5000…`, and the exact two's complement
  for a negative) — IEEE 1800 §6.12.2. Every lane (blocking and nonblocking stores, continuous
  assigns, ports, `always_comb`, function-formal binds, every primitive cast) now takes one exact
  conversion at every width, including targets wider than 128 bits. `±inf` and NaN store 0
  (Verilator; Icarus stores all-x — recorded in ROADMAP §2).
- **A primitive cast of a real-valued call or of `$random * 1.0` names its operand once at every
  width**: `longint'(rf())` called `rf` 24 times and `longint'($random * 1.0)` drew several
  times; both now evaluate once, like both oracles.
- **A same-width copy of a real (`wire [63:0] cw = rv;`) reads the converted value** when a
  process writes the real: it read the IEEE-754 word (`4072c00000000000` for 300.0, both oracles
  `12c`).

### Fixed — a net driven from an initialised variable no longer edges on the value it held before the initializer

- **A continuous driver that reads a declaration-initialised variable no longer makes events out
  of the value it computed before that initializer landed**: `reg r = 1; wire w = (r !== 1'b1);`
  settled `w` to 1 on the variable's default `x` and re-evaluated it to 0 once `r = 1` had landed,
  and both hops reached the waiters — `always @(posedge w)` printed `P 0`, `always_ff @(posedge
  w) c <= c + 1` counted one, `always @(posedge w or negedge q)` ran at time 0, a child's edge
  waiter on that port, a copy `wire c = w`, `$isunknown(r)`, `int r = 1; (r !== 1)` and a chain
  through such a net did the same — where both Icarus Verilog and Verilator print only the level
  line `W 0 w=0`. Both kernels now settle those drivers again after the initializers and take the
  net's time-0 transition from its declared default to the settled value (IEEE 1800 §6.21). The
  single time-0 transition that remains keeps vitamin's rule (`z → 1` posedge, `z → 0` negedge);
  the tools split on it and it is recorded in ROADMAP §2. All three backends.
- **The time-0 settle's events are delivered before the first `initial` batch, and the processes
  they wake run after that batch and before the processes the batch's own writes wake**, as in
  both tools: `initial $display("I")` prints before `always @(w) $display("W")`; `always @(w) x =
  5;` runs before an `always @(s)` woken by `initial s = 1;`, which now reads `x=5` (it read `0`
  on a constant `wire w = 1'b0` before, and both tools print `5`); an `initial begin @(posedge w);
  … end` armed at time 0 no longer falls through on the settle's own edge (`reg r = 0; wire w = r
  | 1'b1;` printed `got 0`); a process the batch's write reaches through a continuous assign
  (`always @(u)` on `wire u = ~s;` after `initial s = 0;`) also runs after the settle-woken one;
  an `always_comb` reading a settled net runs once at time 0 (it ran twice on a constant driver;
  Verilator runs it once, Icarus Verilog twice). Since the `always_comb` time-0 fix above it runs
  twice, as Icarus Verilog does.

### Fixed — a constant-driven net no longer posedges at time 0

- **The time-0 settle of a net whose every continuous driver is built from literals alone is
  not an edge**, as in both Icarus Verilog and Verilator: `wire w = 1'b1; always @(posedge w)`
  printed `P 0`, `wire v = 1'b0; always @(negedge v)` printed `N 0`, `always_ff @(posedge w)
  q <= ~q;` flipped `q` once, `initial @(posedge w)` fell through at time 0, and a copy, a
  multi-driver constant, a hierarchical port copy, a concat of constant wires, `$clog2(2)` or
  `4'(1)` did the same — 120 counters on constant-driven wires counted 120 where both tools count
  0. The level waiter on the same net still runs once at time 0, as both tools do. A driver that
  reads a variable keeps its time-0 edge (`reg r = 0; wire [1:0] w = {r, 1'b1}` prints `P 0 w=01`
  in both tools and in vitamin), and a value written to the net later in time 0 or at any later
  time edges as before. All three backends.

### Fixed — a net that settles to x at time 0 no longer wakes its readers

- **A continuous driver whose time-0 value has no definite bit hands no event to `always @(w)`,
  `always @(w or c)`, `always @*`, `wait` or an in-line `@(w)`**, as Icarus Verilog does: `wire w =
  r + 1;` before any `initial` writes `r`, `~r`, a gate, a delayed `assign #5` (x until its first
  write lands), a multi-driver / `wand` x and `assign w = 1'bx;` printed an extra `W 0 w=x` line,
  or stored x through `always @(w) q = w;` over a `reg q = 9`, or counted one wake too many. A
  settled value with a definite bit anywhere (`1'b1`, `4'd5`, `r & 4'b0011` = `00xx`, `{1'bz,
  1'b0}`, any element of an unpacked array) keeps its time-0 wake; a definite value written later
  in time 0 wakes as before; edge waiters, VCD and `$display` reads are unchanged. All three
  backends.

### Fixed — an `always` sensitive only to constants runs once at time 0

- **`always @(K)`, `@(K[0])`, `@(K[3:0])`, `@(p::C)`, `@(K or K2)` and every other header level
  list whose terms are all constants now run once at time 0 and never again**, as Icarus Verilog
  and Verilator do — for every constant kind (parameter with a per-instance override, `localparam`,
  genvar, enum label, `$unit`, real, string, generate-scope and imported constants, a select of one)
  and in every instance and generate copy. Such a list was `VITA-E3009` while a `$finish` reaching
  time 0 could erase the run; that closed in the previous entry, so a `$finish` in the first
  `initial`, in a child module, after `#0`, in a task, behind an event or inside a sibling
  `always @(K)` leaves the run and its writes in place (`final` sees them). The other refusals of
  the lane (a body that can suspend, `iff`, `always_ff`, an edge sibling) are unchanged and their
  message ends with that reason.

### Fixed — `$finish` ends the run at the end of its time step

- **The processes already woken in the `$finish` time step run.** `$finish` used to end the run at
  the statement: an `always @(u)` woken by a write the finishing block had just made, a later
  `initial` at the same tick, a time-0 `always @(w)` woken by the settle, an `always_comb`, a
  cont-assign chain, an event-woken `initial` and a `#0` fork child were all dropped. `initial
  begin #1 u = 7; $finish; end` beside `always @(u) m++;` now prints `m=1` in `final`, as Icarus
  Verilog and Verilator do (was `m=0`).
- **A pending non-blocking update at the `$finish` tick applies.** A clocked `cnt <= cnt + 1` on the
  posedge that reaches `$finish` lands (`cnt=3`, was `cnt=2`), `$strobe` / `$monitor` from a woken
  process print, a `#0` continuous assign due in that step is delivered, and a `cover property`
  sampled on that edge counts it. Time never advances past the `$finish` tick; `$stop` and `$fatal`
  still end the run at the statement, and a `$fatal` reached while the step drains ends the run as
  an error.

### Fixed — casts and formal binds evaluate an impure operand once

- **A cast evaluates a function call or `$random` once, and keeps its sign.** A cast to a 2-state
  type or a widening size cast named its operand once per bit: `int'(f())` over a
  `logic signed [7:0]` function that prints a line printed it 8 times and gave `000000fd`, where
  both reference tools print it once and give `fffffffd`. vitamin now calls it once and
  sign-extends: `int'(f())`, `longint'(f())`, `integer'(f())`, `int'(int'(f()))`, `16'(f())`
  (`fffd`, was `00fd`) and `64'(fi())` over an `int` function (`fffffffffffffffd`, was
  `00000000fffffffd`).
- **`$random` inside a cast draws once.** `int'($random)` drew 32 times and kept the last draw;
  `longint'($random)` was zero-extended; `byte'($random)` drew 8 times; `int'($random*1.0)` drew
  4 times. Each now draws once, so the value and every later draw match Icarus Verilog's stream
  (`int'($random)` on the third draw is `8484d609`; `longint'` of it is `ffffffff8484d609`).
- **A real-valued call converted to a 32-bit or narrower integer is called once** (`int'(rf())`,
  `byte'(rf())`, `integer'(rf())`), and an array index `m[int'(f())]` calls `f` once and reads the
  element both tools read.
- **A call argument bound to a 2-state formal** (`bit`, `byte`, `int`, …) is coerced once instead
  of once per bit; its value is unchanged. Continuous assigns and `always_comb` blocks over nets
  give the same values on every backend.
- Still open (recorded in the roadmap): a cast over an operand whose width vitamin does not know at
  elaboration — `q.sum()` on a queue, a `string`, a hierarchical call — keeps the old per-bit shape
  and the unsigned widening (`longint'(q.sum())` gives `00…fd` where Verilator gives `ff…fd`);
  `longint'` of a real-valued call still calls it 24 times; a size cast of an operator over a signed
  call (`40'(sf(1) + 8'sd0)`) calls it twice; `gp[0][$urandom] = 1'b1;` draws twice; and a
  function called from a continuous assign still runs more often than in the reference tools.

### Fixed — constants in event controls

- **An `always` whose event list names a constant beside a signal runs once at time 0.**
  `localparam int K = 99; always @(K or clk) $display(…);` printed only on the `clk` changes, where
  both reference tools also run it once at time 0. vitamin now does, for every constant kind — a
  parameter (per-instance overrides included), `localparam`, genvar, enum label, a `$unit` or
  imported constant, a package constant `p::C`, and a constant select such as `K[0]` — so
  `x = K + 1;` in such a block reads `x=100` at time 1 instead of `x`. This covers an `always`
  written in the source whose list has no edge term and no `iff`, and whose body cannot suspend.
- **A package constant is a constant in every event control.** `@(p::C)`, `@(posedge p::C)`,
  `@(p::C[0])` and `x = @(p::C) 7;` were refused with `VITA-E3009` ("must name a package
  variable"); an edge or in-body term on one now simply never wakes, as in both tools, and a header
  level term beside a live one runs once at time 0.
- **A constant select beside a live term.** `always @(K[0] or clk)`, `@(clk or K[2])` and a generate
  `@(K[g] or clk)` were refused as single-bit level controls; they now run as both tools do.
- **New refusal.** An event control on a select of a constant whose index is a changing net —
  `@(K[i])`, `@(posedge K[i] or posedge clk)`, in every lane — never woke, at exit 0; it is now
  `VITA-E3009` ("… a select of a constant indexed by a net that can change, is not supported").
- **Messages.** The refusal of a level control on a net select now covers element selects and no
  longer says "single-bit" for a whole `a[1]`; the refusal of a header list with no live term prints
  the constant as written and says why this block could not run at time 0.
- Still open (recorded in the roadmap): a header list whose every term is a constant
  (`always @(K)`) stays refused, because vitamin's `$finish` ends a time step without running the
  processes already woken in it; a level control on a net select stays refused; an index that
  reaches a changing net only through a concatenation, a system function or a hierarchical name
  still never wakes; a body holding `wait (c)`, a `fork … join_none`, an imported package task or a
  recursive task keeps the old behaviour (no time-0 run); and a process can run twice in one step
  when a second term changes after it was triggered.

### Fixed — hierarchical references inside inlined function bodies and beside them

- **A hierarchical read inside a plain (non-`automatic`) function body is sized by its declaration.**
  `function [15:0] f; bit [7:0] b; b = u.lv; f = b;` printed `f0` where both reference tools print
  `00f0`; `f = u.lv + 1` printed `000000f1` for `00f1`; a narrowing return or input
  (`function [3:0] f4; f4 = u.lv;`) kept all eight bits (`f0` for `0`). The same holds for a
  hierarchical function call `u.f(x)` and for a hierarchical select (`u.a[7:0]`, `u.v[i]`,
  `u.v[i +: 4]`, `u.ia[0]`): each now carries its declared width, sign and `real`-ness (IEEE 1800
  §11.6.1 context widths, §10.7 assignment truncation).
- **A hierarchical `real` in a function body converts like a local one.** `u.r = 45.6` stored into an
  integral result printed its raw IEEE-754 bits (`4046cccccccccccd`) and now rounds to `002e`
  (negative values: `ffd2`). `{u.r, 4'h1}`, `16'(u.r * q8)`, `{2{u.r}}` and `$display("%h", u.r)`
  ran silently and are now `VITA-E3009`, as they already were for a local `real` (both tools reject
  the first three).
- **A signed hierarchical index selects its negative element.** `mg[u.k]` with `u.k = -1` on
  `mg[-3:2]` gave `VITA-E4002` and `xx`; it now reads `9f`.
- **Casts, `$bits`, `==?`, `case` and fill literals over a hierarchical reference.** `16'(u.sv)` of a
  signed `-3` printed `xxfd` and now `fffd`; `int'(u.r)` printed `-858993459` and now `46`;
  `$bits(u.x)`, `$bits` of a function that reads one, and `u.lv ==? 8'hf?` were refused with
  `VITA-E3009` and now answer; `case (u.sv) -8'sd3:` and `'1` / `'0` compared against a
  hierarchical reference now match both tools.
- **Streaming concatenation of a hierarchical reference** in a module statement, an `automatic`
  function or a task (`m = {>>{u.lv}}`, `{<<{u.lv, 4'h1}}`) was refused and now prints verilator's
  value (`1100011000000000`, `3600`, `86c0`; iverilog does not support streaming). The same stream
  stored into a target of its own width inside a plain function also runs.
- **New refusal.** Inside a plain (non-`automatic`) function, a stream of a hierarchical reference
  stored into a target of a DIFFERENT width is now `VITA-E3009` ("… §11.4.14.3 left-justifies it,
  which the inlined body does not do (declare the function `automatic`, or store the stream into a
  variable of its own width)"), where it used to print a right-justified wrong value. A file with an
  uncalled `automatic` function that calls such a function is refused too.
- Still open (recorded in the roadmap): a hierarchical width whose declaration folds through a
  unary operator, `/`, `%`, a narrow or signed sized literal or an `int` / `integer` parameter keeps
  its old behaviour; so do a `real`-returning hierarchical call, a two-dimensional hierarchical
  select, a net with a negative low bound, generate-scoped / instance-array / upward references,
  and the local (non-hierarchical) stream inside a plain function, which is still right-justified.

### Fixed — a parameter override that is an operator expression wider than 64 bits

- **An override such as `#(.P(~128'd0))`, `-128'sd1`, `~65'd0` or `128'd3 * 128'd5` binds at its
  own width.** Onto an untyped `parameter P = 1` these bound 32 bits (`ffffffff`, `0000000f`) where
  both reference tools bind 128 or 65 bits; `~128'd0 % 128'd7` was wrong in value too. Onto a
  `parameter logic [127:0]` the same overrides were zero-extended from 64 bits
  (`0000000000000000ffffffffffffffff`). The override is now folded at its self-determined width
  (IEEE 1800 §11.6.1) through every override channel: named and positional `#()`, `defparam`, and
  an interface instance.
- **Shifts, division, modulus, `**` and wide declared names in such an override no longer fail.**
  `#(.P(128'hFF << 64))`, `~128'd0 >> 1`, `128'hFF…FF / 128'd3`, `~W` over a `parameter [127:0] W`
  and `~pk::PW80` over an 80-bit package parameter were refused with `VITA-E3009` (or bound one bit);
  they now bind the value both tools print.
- The widening applies to "plain" trees only: every operand of a comparison, cast, concatenation,
  shift count, exponent or select index is a literal or a name, and every other operand has the
  sign of the whole expression. A tree with a signed and an unsigned operand mixed, an operator
  inside one of those positions, a `'1`-style fill, or an `x`/`z` bit keeps its previous binding
  (32 bits, or `VITA-E3009`). The shared constant fold is wrong in exactly those shapes on the
  `localparam` side too (recorded in the roadmap), so widening them would have turned loud cells
  into wrong values. An operator override of at most 64 bits is unchanged.

### Changed — artifact `format_version` is now 34

The inline-function fixes below needed two new entries in the frozen simulation IR — a real→integer
assignment conversion and an x/z→0 conversion, each naming its operand once — so the artifact
`format_version` moved from 33 to 34. A `.velab` or `.vu` written by an older build is refused at
the header gate with `VITA-E9001` instead of being read; rebuild the artifact (`vcmp` / `velab`, or
just re-run `vita`). `run.json`'s `format_version` field read 34 until the `always_comb` time-0
fix above moved it to 35.

### Fixed — inline function calls: real actuals and right-hand sides, 2-state locals, class-field widths, one-draw narrowing

- **A real actual that is a function call, or contains one, is converted to an integral formal.**
  With `rf` returning 300.7, `o = pb(rf(0))` into `input byte` printed `012d` where both reference
  tools print `002d`, and `%h` of the same call, or a select of a `longint` formal bound to one, was
  refused with `VITA-E3009`. The value is now rounded and narrowed the way the assignment would do it
  (IEEE 1800 §6.12.2), for every formal width including more than 128 bits (a magnitude of 2^127 or
  more saturates, as a module-level assignment already does), and the call is evaluated exactly
  once — a `$random` inside the actual draws once, as in iverilog. A real variable or literal actual
  was already converted.
- **A real right-hand side assigned to an integral return or local inside a function body is
  converted.** `f = r + x;` with a `[7:0]` return, `x = 254` and `r = 1.5` printed `0100` where
  both reference tools print `0000`; with `r = 0.6`, `fn = -r - x` printed `fffe` for `00fe`. The
  rhs is now rounded, narrowed and sign-stamped to the target; a `real` local or return is
  unchanged.
- **A 2-state local inside a function body drops x and z.** `bit [7:0] b; b = x; f = b;` with
  `x = 8'bx000_0111` printed `X7` where both reference tools print `07`, and the same for `int`,
  `byte`, a signed `bit`, a `z` input and a chain `b = x; b = b + 1;`. A `logic` local still keeps
  the `x`, as it should.
- **A class field passed to a function or read in its body is sized by the field.** With
  `bit [7:0] bu = 8'hC3` and `byte sf = -3`, `i16(c.bu)` into a 16-bit formal printed `xxc3` and
  `s16(c.sf)` printed `xxfd` where both reference tools print `00c3` and `fffd`; `fw = c.sf` into a
  `signed [63:0]` return printed `00000000fd` for `fffffffffffffffd`. A size cast of a signed field
  (`16'(c.sb)`) was `xxfd` and is `fffd`.
- **A call, class field, array element or `$random` bound to a narrower or signed formal is
  narrowed once.** `sgn($random)` into `input signed [15:0]` passed the full 32-bit draw
  (`12153524`) where iverilog passes `3524`; `in4s(c.u7)` with `u7 = 7'h55` into
  `input signed [3:0]` gave `55` for `05`; a 4-state class field with an `x` bit into a 2-state
  4-bit formal gave `X3` for `03`. The value is now narrowed, sign-stamped to the formal and, for a 2-state formal, cleared of x/z,
  with the actual evaluated once. A SIGNED `$random` widened into a wider formal is still
  zero-filled (`flong($random)` `000000000000b2c28465` against iverilog's
  `ffffffffffffb2c28465`); that case is recorded as open.

### Changed — artifact `format_version` is now 33

The `string'(e)` cast below needed a new entry in the frozen simulation IR, so the artifact
`format_version` moved from 32 to 33. A `.velab` or `.vu` written by an older build is refused at
the header gate with `VITA-E9001` instead of being read; rebuild the artifact (`vcmp` / `velab`, or
just re-run `vita`). Nothing else about the staged flow changed: `vcmp → velab → vrun` is
byte-identical to the one-shot run on every design measured.

### Changed — diagnostic text for duplicate declarations and package frames

- A duplicate parameter reported inside a transparent `generate … endgenerate` region used to cite
  IEEE 1800 §6.20.1 and say "a parameter port list and the <unit> body are ONE declarative scope",
  naming a construct the file need not contain, and said "module" even inside an `interface`. It now
  names the unit it is really talking about, and a pair that a transparent region contributed gets
  its own sentence: ``a `generate … endgenerate` region with no block label is TRANSPARENT — its
  declarations belong to the enclosing <unit> scope (IEEE 1800-2017 §27.2/§27.3)``.
- A diagnostic raised inside a `package` body now reads `[in pk]` instead of `[in $pkg$pk]`.
  `$pkg$` is vitamin's internal storage prefix for a package; the waveform and observability scope
  names are unchanged.
- `VITA-W3056 … redeclared; first declaration used` is gone for a duplicate routine: the sentence
  was false (the second body was the one that ran) and the design is refused now. The warning
  survives, with corrected wording, for a duplicate inside a labelled generate block, which vitamin
  cannot yet call into.

### Fixed — string casts and `string` conversions, colliding declarations, duplicate parameters, copy-net read-through, generate-scope names, constant shadows

- **`string'(e)` casts an integral to a string, and every integral-to-string conversion now follows
  IEEE 1800 §6.16.** `s = string'(24'h610062);` was a parse error (`VITA-E2002 expected expression,
  found keyword 'string'`) where both reference tools print `len=2 s=ab`; it now runs on every
  operand width (7, 8, 16, 24, 64, 72 bits), on a `reg`, a concatenation, an enum and a packed
  struct, nested inside itself, as a `string` argument, and inside `==`, `inside`, `.compare()` and
  a `case` scrutinee. Beside it, the IMPLICIT conversion vitamin already performed on a
  `string`-typed assignment kept NUL bytes and read an unknown bit as 1: `string s = 24'h610062;`
  printed `a\0b` with length 3 where both reference tools print `ab` with length 2, and
  `16'h61zz` with an `x` nibble produced a `0xF0` byte instead of dropping it. NUL bytes are now
  removed and unknown bits read as 0 — at a module string assign, a dynamic-array or queue element
  store, a frame-local write, a formal bind, a string formal's actual, a string concatenation's
  parts and both operands of a string comparison. The PACKED-ASCII surface is deliberately
  unchanged: `$display("%s", 24'h610062)`, `$sformatf`, `$fopen`, `$sscanf` and `putc` still see the
  packed bytes, as they do in both reference tools. `string'(real)`, `string'(x).len()` and
  `localparam string S = string'(…)` stay loud — no two reference tools agree on any of them.
- **A parameter name declared twice in one module or interface scope is refused.**
  `module top #(parameter int P = 3); parameter int P = 7;` printed `P=7` at exit 0 where both
  reference tools reject the design (IEEE 1800 §6.20.1 / §23.2.3). The refusal is `VITA-E3009` on
  the second declaration with a note at the first, and it covers the ANSI header plus body, two
  declarations inside one header, the non-ANSI form, `parameter` against `localparam`, a
  `parameter type`, a labelled generate block (§27.3), a package body (§26.2) and a transparent
  `generate … endgenerate` region (§27.2). A module instantiated twice reports once, not twice.
  Legal shapes are untouched: one `localparam` per generate-loop ITERATION, a generate block
  shadowing a header parameter, an imported or `$unit` name shadowed by a local declaration, and
  overrides.
- **A copy net that sign-extends is read through with the writing process's own value.**
  `logic signed [7:0] v; logic [15:0] c; assign c = v;` — after that process's own `v = 8'hA5`, a
  read of `c` printed `xxxx` where both reference tools print `ffa5`. It now reads through in a
  called task or function, in a nested callee, in a static task, in an in-bind actual, inside an
  operator, in a wider context and in the writing process's own body; a chain through a same-width
  copy follows. Equal-width copies, settled reads and designs that never write the source are
  byte-identical to before, and zero-extending, truncating and part-select right-hand sides keep
  their previous value — the two reference tools contradict each other there.
- **A generate block is spelled the way IEEE 1800 §27.4/§27.5 spells it, and an instance array of a
  portless module runs.** `gi[0].x` on a conditional or `case` generate block printed a value at
  exit 0 where both reference tools refuse it — only a generate-`for` iteration has an index — and
  the reverse mistake `gl.x` on a loop scope was accepted the same way. Both are now
  `VITA-E3010` with a hint that names the block and the spelling that works, at every depth, for
  reads, writes, array elements, part-selects, event controls, nested and unnamed (`genblk1`)
  blocks and cross-instance paths. Separately, `module ch; … endmodule` instantiated as
  `ch w[1:0]();` was refused with ``instance array `w`: child `ch` has non-ANSI ports`` — an empty
  port list read as a non-ANSI one — where both reference tools print the design's output; a
  portless child now runs as an array, with parameter overrides, hierarchical writes, `.*`, `%m`,
  generate nesting and the observability rail all matching the ported equivalent. A child with a
  NON-EMPTY non-ANSI header is still refused.
- **A bare name that a constant shadows is no longer read as the net.** With `logic [15:8] V;`
  beside a generate block declaring `localparam int V = 99;`, `V[15:12]` read the net (`6` where
  both reference tools print `0`), a `string` constant's `.len()` read the net's length, and
  `V.push_back`, `V = '{…}`, `V.size()`, `V.sum()`, a class-handle member, an array port connection
  and an instance-array port connection all took the net silently where both reference tools reject
  the design. Eleven such readers now ask the same resolver the rest of the elaborator uses: a name
  that resolves to a constant either folds, or is refused by name. Three false refusals disappeared
  with it — a hierarchical task call whose actual is an ordinary constant (`top.sh(V[7:0])`, both
  reference tools print `A=63`) and a method on an unshadowed `localparam string`.
- **An event control on a name that cannot change no longer fires, and no longer refuses the
  process.** `always @(posedge K)` on a `localparam`, in a process header, a task body or a frame
  body, was `VITA-E3010 undeclared net/variable` where both reference tools simply run the design
  and never wake — the term is now dropped and the process never wakes, matching them. The same
  applies to the in-body `@(…)` form, including a mixed wait (`@(posedge K or posedge clk)`), which
  now arms on the live term. A LEVEL term on a constant in a process HEADER is still refused, but
  only when no live term remains — `always @(V or W)` keeps running on `W` — and the message is now
  true about the program (``a constant cannot wake a process``) instead of calling a declared
  `localparam` undeclared.
- **Two declarations of one name in a module, interface or package body are refused.** IEEE 1800
  §3.13 makes such a body one name space, and vitamin had a duplicate check inside each binder
  separately and none across two. Two `function int f` in one module warned ``VITA-W3056 function
  `f` redeclared; first declaration used`` and then ran the SECOND body (`RD=49` where the first
  answers 44) — the warning was false — while the same pair in a package body said nothing at all;
  and a function declared beside a `wire`, `logic`, `parameter`, `localparam`, port, `genvar`,
  instance, named block, `fork` label, generate-block label, `typedef`, `class` or enum label of
  that name printed a value at exit 0 where both reference tools reject the design. All of these are
  now `VITA-E3009` on the second declaration with a note at the first: ``` `f` is declared twice in
  this module: as a function and as a net — a module body is ONE name space (IEEE 1800-2017 §3.13),
  so a name is declared there once ```. The refusable combinations are not a hand-written list: every
  unordered pair of the fourteen declaration kinds (105 pairs) was measured against both reference
  tools, and the two combinations they accept — a non-ANSI port and its own `wire` or `logic`
  declaration — are untouched, as are the three they disagree about (a port beside a `parameter`, a
  `localparam` or a `genvar`). A module instantiated many times reports once. Names the parser itself
  synthesizes are never reported; a `$unit` declaration shadowed by a local one of the same name
  stays legal (§26.4), and a labelled generate block's CONTENTS are its own scope (§27.3), so they
  do not collide with the enclosing module.
- **A duplicate parameter is refused in a module or interface that is never elaborated.** The check
  used to run once per INSTANCE, so `module dead #(parameter int P = 3); parameter int P = 7;`
  instantiated only under `generate if (0)` — or not instantiated at all — exited 0 where both
  reference tools reject the file; it now runs once per definition, with or without `--top`. A
  `genvar` colliding with a `parameter` or `localparam` of the same name is refused with it.
- **A block that declares one local twice is refused.** `begin : b int x = 1; int x = 3; end`
  printed `x=3`, and the same duplicate inside a static `task` body printed `x=43`, where both
  reference tools reject the design; both are now `VITA-E3009`. A nested block that redeclares an
  enclosing block's name is still legal and still runs.
- **A call to a modport is refused.** `w.mp(40)`, where `mp` is a `modport` of the interface
  instance `w` and an imported routine of the same name exists, silently called the routine
  (`R=44`); both reference tools resolve the dotted name to the modport and refuse the call, and so
  does vitamin now, in the function and task-enable spellings alike. Declaring a `modport` beside an
  import of that name is unchanged — the reference tools disagree about it.

### Fixed — runtime continuous-assign delays, hierarchical leaves in a size cast, module-net writes from a function

- **A `function` or `task` declared inside an interface body runs.** Declaring a routine in an
  `interface` was `VITA-E3009 functions/tasks inside an interface are outside the MVP`, with a
  `VITA-E3010` at every call; the routine now elaborates exactly as the same text in a module does.
  Its static locals are one set per interface instance, `%m` names that instance (`top.u.sc`), and
  recursion, loops, delays, output formals, void functions, packed returns, generate-nested
  instances, continuous assigns, `always_comb`, hierarchical calls from the parent (`u1.bump(3)`)
  and constant folding in a `localparam` or a header parameter default all print the reference
  tools' values; `--obs-dir`, `--probe` and the VCD match the module twin. A routine declared beside
  `import pk::*` now wins the wildcard, as both reference tools do. Three name-resolution defects
  were fixed with it, in the interface lane AND in modules: an explicit `import pk::t;` beside a
  locally declared `t` silently ran the package routine and is now refused (IEEE 1800 §26.3); the
  same refusal used to fire for an import at COMPILATION-UNIT scope, which is legal — the local
  declaration simply shadows it (§26.4) — and now runs; and a name used before it is declared inside
  an interface body is now caught by the same `VITA-E3010` the module lane has always raised (IEEE
  1800 §6.10), where it used to run and print a value no reference tool produces. A `modport` sharing
  the name of a routine declared in the same interface is refused.
- **An interface body applies its package ROUTINE imports.** `import pk::g;` (or `import pk::*;`,
  or the same import in the interface header) followed by a bare `g()` inside an `interface` was
  `VITA-E3010 call to undeclared function`, and a `localparam` computed by an imported constant
  function was `VITA-E3009`; both now print the reference tools' value — functions, tasks, an
  output formal, a block-local, a loop, a delay, an `always_comb`, a member read from the parent
  and a generate-nested instance. A bare call inside an interface also used to resolve to the
  ENCLOSING module's routine of the same name and print its value silently (`I=1040` where both
  reference tools print `I=44`); it now resolves in the interface's own scope, and a call to a
  routine only the parent imported is refused. A static package routine called by its scoped
  spelling (`pk::f()`) from sibling interface instances of one parent instance keeps sharing one
  set of locals, as before and as both reference tools do. A `function` or `task` DECLARED inside
  an interface was still loud at that point; it runs as of the entry above.
- **A package-scoped call reaches every same-package callee the way an import does.** `pk::g()`
  whose callee `h` declared a local with an initializer (`int x = a*2;`), read a static local
  before writing it, used `if`/`for`/`case`, an unpacked local, or called `g` back was
  `VITA-E3010 undeclared net/variable top.$func$pk::g.x` or `VITA-E3009 … not reducible` while
  `import pk::g;` ran; both spellings now print the reference tools' value, also under a
  generate-for and from several instances. A call inside a declaration initializer
  (`int y = k(a) + 2;`) now binds to the package's own `k` on every spelling; it used to bind to
  a same-named function of the CALLING module (1002 for the reference tools' 44). A static package
  function whose local keeps its value across calls, and a body that reads its own return variable
  before assigning it, stay loud on the scoped spelling (ROADMAP §2 records the per-scope copy the
  other spellings print).
- **A continuous assign with a VARIABLE delay now delays.** `assign #(dv) y = a;` with `int dv = 5`
  took effect immediately; both reference tools delay by the value at the moment the right-hand side
  changes. Expressions (`#(dv + 1)`, `#(P * dv)`), `real` variables, an `x` delay (zero) and a
  negative one (never fires) follow the same rule, on `assign`, net delays and gate primitives.
  Constant delays are unchanged byte for byte. The artifact `format_version` is now 32 (a
  `.velab` / `.vu` from an older build is refused at the header gate).
- **A hierarchical net or function call inside a size cast is sized by its declaration.**
  `16'(u.hs * q8)` printed `0000xx20` where both reference tools print `00000120`; part-selects,
  unpacked elements, `$signed(u.hu)`, a two-level path, an inline function body and a `case`
  selector the same. A child net whose range names a PARAMETER (`logic signed [W-1:0] hw`) is
  sized too: the child's defaults, the instance's `#()` overrides, its localparams, `$clog2`, a
  two-level path and a param-width port all fold; a typed parameter, a `defparam` design and
  arithmetic over sized literals only still decline (x), listed in ROADMAP §2. An INTERFACE member
  is sized the same way: `16'(w.uh * sq8)` over `interface ifc; logic [7:0] uh;` and `ifc w();`
  printed `00000080` for both reference tools' `0000bb80` (the signed twin `ffffff90` for
  `00000090`, and a `case (w.s8 * sq8)` selector missed its arm); a parameterised interface
  (`ifc #(.W(16)) w();`) folds its width in the instance's environment. A member reached through a
  module's interface PORT still takes the old width (one reference tool).
- **A function whose body writes a module variable is accepted** where it was refused as "outside
  the frame-call subset": `function automatic int fw(input int v); acc2 = v + 2; return v;` under
  `always_comb r = fw(src);` runs as in both reference tools, including a part-select write, calls
  in `$display`, `?:`, `case`, loop conditions and `always_ff`. The HIERARCHICAL call runs too:
  `r = u.fw(3)` printed E3009 where both reference tools print `HIER r=3 acc2=5`; a `$display`
  argument, an `if` / `case` / loop condition, a `for` step, a `$sformatf` argument, a `?:` arm, a
  short-circuit operand, a nested call, a two-level path `m.u2.fw(3)`, a call from a task body, an
  `always_comb` and an `always_ff` caller all run, with the return and formal widths taken from
  the callee's declaration in the instance's parameter environment (`#(.W(16))`). Two processes
  of the parent, one of them `always_comb`, calling the same function are refused as two drivers
  (verilator MULTIDRIVEN). A call from a continuous assign, a `force`, another function body, a
  package-scoped spelling, or a hierarchical path that walks outward / absolute or through a
  generate scope or an instance array is refused with a message naming the position.

### Fixed — dynamic-storage wakes, case selector width, `always_comb` task calls

- **A write to a dynamic array, queue, associative array or string re-runs the `always_comb` /
  `always_latch` / `always @*` blocks that read it.** Such blocks ran once at time 0 and kept a stale
  value: `always_comb n = w.size() + 100;` stayed `100` after `w = new[4]` (both reference tools
  `104`), a `foreach` sum over a dynamic array stayed 0, `s.len()` stayed at the old length. Every heap
  mutation now wakes the readers of the handle; no waveform or probe bytes change (handles have
  neither), and designs without such a reader are byte-identical.
- **The case selector and every case item are sized together** (IEEE 1800 §12.5). `case (a8 * b8)
  32'h0000fe01: …` compared the 8-bit product and took the `32'h00000001` item where both reference
  tools take `fe01`; shifts, unary minus, the signed twins and `casez` / `casex` the same. Operator
  selectors and items are evaluated at the common width with the collective sign.
- **A task whose body writes a module variable is not a second driver of it** in the two-driver check:
  `always_comb tw(src);` with `acc = v + 1` in the body beside `int acc = 0` was refused; both reference
  tools run it. An `inout` actual and two `always_comb` writers still are. A frame task call's actuals
  are now part of the block's inferred sensitivity, so the block re-runs when an actual changes.

### Fixed — dynamic-array introspection, call leaves, `always_comb` call actuals

- **`$size`, `$high`, `$right`, `$low`, `$left`, `$increment`, `$dimensions` and
  `$unpacked_dimensions` of a dynamic array or queue are its runtime geometry.** They folded to
  the ELEMENT's packed width (`$size(da)` printed `32` for both reference tools' `3`; `$high(q)`
  `31` for `1`; a `for (i < $size(da))` loop ran 32 times). An associative array's `$size`, a
  replication count built from `$size(da)` / `$bits(da)` and a negative count (`$increment(da)`)
  are refused instead of silently answering 32 / 0 / a two's-complement pattern. Known and filed:
  an `always_comb` / `always @*` block reading a dynamic array, queue or string is not re-run when
  the handle is resized or written (a handle has no event channel yet), so such a block can hold a
  stale value until another variable it reads changes.
- **A user function call as a leaf of an expression carries its declared return sign** (IEEE 1800
  §11.6.1). `function [31:0] f; f = id8(a8) * b8;` printed `00000001` for both reference tools'
  `0000fe01`, `16'(ids8(s8) * q8)` printed `0020` for `0120`, and a region made only of
  `automatic` calls folded at 8 bits; the scoped spelling `pk::f(…)` is resolved like the bare
  import.
- **A user-call actual bound to an `input` formal is a read for the two-driver check.**
  `always_comb a = id8(u8) * b8;` beside `logic [7:0] u8 = 8'hF7` was refused as a two-driver
  conflict on `u8` (both reference tools print `f609`); `output` and `inout` actuals still count
  as writes.

### Fixed — formal defaults, call actuals, `always_comb` system-function arguments, `$bits`

- **A package routine's formal default value is evaluated in the package's scope** (IEEE 1800
  §13.5.4). `function automatic [31:0] gd(input [15:0] a = x)` called as `gd()` used to read the
  calling module's `x` (or its `localparam`, or its own function of the same name as a default's
  `h()`); every lane, the named-argument spellings and the scoped `pk::gd()` call now evaluate the
  default in the package, and a sibling routine named by a default is reachable there.
- **A call actual takes its formal's declared width as its context on the inline lane**
  (§13.5.3 / §11.6.1). `idw(u8 * b8)` into `input [31:0]` folded the product at 8 bits
  (`00000009` where both reference tools print `0000f609`), at module scope and inside function
  bodies alike; the `automatic` twin was already right.
- **A system function's argument in an `always_comb` right-hand side is a read.** `always_comb
  a = $signed(u8) * q8;` beside `logic [7:0] u8 = 8'hF7` was refused as a two-driver conflict on
  `u8`; so were `$clog2(u8)`, `$bits(u8)`, `$countones(u8)` and a size cast. Write destinations
  (`$sscanf`'s targets, `$fgets`'s buffer, the seed of `$random(seed)` / `$dist_*(seed, …)`) still
  count as writes.
- **`$bits`, `$size`, `$left`, `$right`, `$low`, `$high`, `$increment`, `$dimensions` and
  `$unpacked_dimensions` return a signed `int`** (§20.6.2 / §20.7). They folded to an unsigned
  constant, so `$bits(u8) + $signed(q8)` with `q8 = -32` printed `000000e8` for `ffffffe8`,
  `$bits(u8) / -2` printed 0 for −4, and a loop bound `i < $size(a) - 8` ran five times instead of
  none.

### Fixed — package routine bodies, real frame targets, sign-stamp leaves

- **A package routine's body now resolves its bare names in the package's scope** (IEEE 1800 §26.3).
  A function or task imported from a package, or called as `pk::g()`, used to bind a bare package
  VARIABLE to whatever the calling module bound to that name — a same-named module net, a generate
  block's local, a module `localparam`, or nothing (`undeclared net/variable`) — and the scoped call
  refused such a body outright; a static routine could not read its own package's constant either.
  Reads and writes (from a task), element and part-selects, transitive same-package callees and the
  wildcard import all bind the package's object now; the routine's own formals, locals, block-locals
  and body-local enum labels still win over a same-named package item, and a name the package does
  not declare still falls back to the caller. `pk::g()`'s refusal now names only that case.
- **A `real` or `realtime` destination inside a frame-lowered function or task no longer widens its
  right-hand side to 64 bits.** `function automatic real f; f = a8 * b8;` with `a8 = b8 = 8'hFF`
  printed `65025.000000` where both reference tools print `1.000000`; so did a real body local, an
  `output real` formal, `return a8 * b8`, an `input real` formal bound at the call, and a `realtime`
  return. The return slot of a real function and of a real class method is a real net now, so the
  call is real everywhere it is consumed (`f() / 2` is a real division, `f() ** 2` no longer `nan`,
  `return '1` is 1.0), and a real frame slot holds a real rather than the integer it was handed
  (`f = f / 4`). A real-returning call passed to an integer formal converts as the tools do.
- **`$signed(e)`, `$unsigned(e)`, `signed'(e)`, a size cast and a primitive cast inside a width
  context are widened to that context** instead of standing the whole expression down to its
  operand width: `function [31:0] f; f = $unsigned(s8) * q8;` (`s8 = -9`, `q8 = -32`) printed
  `00000020` for `0000d820`, and `16'($signed(u8) * q8)` printed `0020` for `0120`. A user call as
  such a leaf still keeps the old lowering (ROADMAP §2).

### Changed — hierarchical names printed by this release

Several fixes below correct the hierarchical name vita prints for a scope. The behaviour is now the
one both reference tools produce, but the **strings changed**: a script that greps `%m` output, an
elaboration diagnostic's `[in …]` context, an instance path or a VCD `$scope` for a literal name may
need updating. What moved:

- The taken `else` branch of a `generate if … else` is named by **its own** label, not the `if`
  branch's (`top.u_sb.g_cf[0].SBOX_TBL` → `top.u_sb.g_lut[0].SBOX_TBL`).
- An unnamed generate block is `genblk<N>` (IEEE §27.6) instead of being invisible.
- A singleton `generate if` / `case` scope no longer shows an internal `[0]`.
- `%m` inside a named block, a fork arm or a statement label appends that label chain; inside a
  subroutine it names the **declaring** scope; inside a class method it names the class's instance.

### Added

- **A package `parameter type` is usable as `pkg::PT`.** `package p; parameter type PT = logic [7:0];
  endpackage` followed by `p::PT w;`, `$bits(p::PT)`, `p::PT'(x)`, a packed-struct member, an ANSI
  port, a subroutine formal or return, `typedef p::PT t;`, a module type-parameter default `= p::PT`,
  a queue or array element, `import p::*`, a chained package alias and a two-package name collision
  all bind the package's type (1-D or multi-dimensional, signed, `bit`, `int`, `localparam type`,
  dims naming a package constant). Every spelling was a parse error before. The explicit
  `import p::PT;` is still refused (ROADMAP §3.b).

- **A multi-dimensional PACKED `parameter type` is carried.** `parameter type T = logic [1:0][3:0]`
  (any packed dimension count, inline or through a vector typedef, also beside unpacked dims) declares
  variables, ANSI ports and subroutine formals, casts with `T'(e)`, answers `$bits(T)` and follows an
  instance override (`.T(logic [3:0][1:0])`, positional, a typedef, `.T(T)`) per instance, including
  its `$size` / `$left` / `$right` per dimension. An override that changes the number of packed or
  unpacked dimensions is refused (F4004 / E3002 naming `T`), as an unpacked-count change already was.
  An ANSI port of a multi-dim packed typedef (`typedef logic [1:0][3:0] t; input t x`) runs too.
  A 2-D `T` as a packed struct/union member, an enum base, a function return type or a non-ANSI port
  stays loud.
- **`run.json` now carries a `wprog` object: why each expression left the native backend's compiled
  lane.** `codegen` beside it counts process bodies, so a body can read `able 1/1` while every
  evaluation of its right-hand sides runs the generic tree walk. `wprog` counts distinct expressions
  — `asked`, `declined`, and a `reasons` map over a closed vocabulary (`width`, `operator`, `call`,
  `sysfunc`, `select_offset`, `shift_amount` and sixteen more) — filing each declined expression
  under its first decline reason, so `declined` is the sum of `reasons` and never exceeds `asked`.
  It is per expression, not per evaluation, and it is `null` on `--backend vm`/`interp` or after a
  fallback, where that backend is not the lane. Values, VCD and `results.jsonl` are byte-identical
  with and without it.

- **`run.json`'s static `subroutines` rows now carry a declaration site, so the two subroutine
  objects join.** Each item gains `decl_file`, `decl_line` and `decl_col` after `sites` — the span of
  the routine's own name, the same triple the `--obs-procs` `subroutine_calls` rows already print, on
  the same `""`/`0`/`0` convention when no span resolver is installed. The join is many-to-many and
  the triple names a source, not a row: one declaration owns one static row per `(module, name)`
  key that names it (a generate copy, an including or importing module, a second spelling) and one
  runtime row per instance, so `sites` is never summed across rows sharing a triple; an `inlined`
  row can share its triple with a `frame` row in another module; a hierarchical callee has a static
  row with `sites: 0`; a class method has runtime rows only. The object's `key` field says so and
  instructs the join instead of denying it. `schema_ver` stays `1` (an additive field).

- **A `parameter type` override's signedness now also follows it through a `T'(e)` cast and a packed
  struct member.** With `parameter type T = logic [7:0]`, an instance writing
  `#(.T(logic signed [7:0]))` used to be refused outright as soon as the module spelled `T'(e)` or
  declared a packed struct member of type `T`; both now bind the override's sign, at every width
  (8, 40, 80 bits), in a constant expression (`localparam int P = T'(8'hF0)`), and in the other
  direction too (an unsigned override of a signed default). An override that changes the type's
  2-state kind, and a `T` used as an enum base, a union member, a function return type or a class
  property, are still refused — and the refusal now names the axis that actually has to match
  instead of refusing on all of them.

- **A `parameter type` override's signedness and 2-state kind now follow the override**
  (`#(.T(logic signed [7:0]))` onto a `logic [7:0]` default, `int`→`int unsigned`, `bit`→`logic`,
  a `typedef` or chained-`typedef` override, an ANSI port, a tf-port formal, an interface header,
  a pass-through `#(.T(T))` and an alias `parameter type U = T`). Only the unpacked dimension COUNT
  still has to match the default, and the refusal now says so; a `T` used as an enum base, a
  function return type or a class property keeps the full shape check.
- **A sibling block-local with NO initializer is its own variable too.** In a `task` or `function`
  body, `begin int x = 44; … end` beside `begin int x; $display(x); end` printed `44` for the second
  block — it was reading the first block's leftover. It now reads the declared type's default (`0`
  for `int`/`byte`/`bit`, `x` for `logic`/`reg`/`integer`), as in the reference tools, on the inline
  route, in an `automatic` task and through a hierarchical call; and two initializer-free siblings of
  a static routine now retain their values independently across calls. Inside a module `initial` or
  `always` body the same pair stays an error, unchanged.

- **Two sibling blocks inside a `task` or `function` body may each declare a same-named local**
  (`begin int x = 44; … end` beside `begin int x = 55; … end`, in static and `automatic` bodies,
  `function void`, `if`/`else` arms, nested blocks, and generate-scoped routines). Each declaration
  owns its storage across re-entry, and a block-local that shadows a module net or a body-top local
  inside a subroutine is no longer refused.
- **Two sibling blocks may each declare a same-named static variable with an initializer**
  (`begin int s = 44; … end` beside `begin int s = 55; … end`, in `initial`/`always` bodies,
  `if`/`else` arms, nested blocks, generate-for bodies and interface bodies). Each declaration owns
  its storage and its initializer runs once at t0, as in both reference tools; the read-before-assign
  refusal remains for an initializer-free pair that reads the other block's leftover.
- **A `function` or `task` declared inside a generate block** (IEEE 1800-2017 §27.3) now elaborates
  and is callable from the block and its nested blocks, shadows a module-scope routine of the same
  name, and is one routine per generate-if branch and per generate-for iteration (a body may read
  its genvar). `%m` inside it prints `top.u.g.show`. Still refused, with a diagnostic: calling it by
  bare name from outside the block (both reference tools refuse too), a hierarchical `u.g.f(x)`, and
  using it in a constant expression. `run.json` `subroutines` names it `g[0]$f`.
- **`W3060 W-ELAB-MULTIDRIVER-STRICT`**: a warning for the two-driver shapes xcelium refuses
  (`*E,MULAXX`) and verilator accepts — a declaration initializer on an `always_ff` / `always_latch`
  variable, and an `always_latch` variable also written by another process. Suppress with
  `-Wno-W-ELAB-MULTIDRIVER-STRICT`.
- **`E8010 E-FLIST-UNTERMINATED-COMMENT`**: a `/*` in a `-f`/`-F` filelist that never closes is an
  error naming the filelist and line, instead of silently swallowing every entry after it.
- `run.json` gains a **`subroutine_calls`** object under `--obs-procs`: how many times each
  function/task was actually entered at runtime, with the declaration `file`/`line`/`col` and,
  under `--obs-procs-time`, self time. It is the dynamic counterpart of the existing static
  `subroutines` census — that one says which subroutines the elaborator turned into frame calls and
  how many call SITES it lowered; this one says how often each ran, and unlike the static object it
  includes class methods and hierarchical calls. The two objects share no key and the file says so;
  an INLINED subroutine has no row here, and `subroutines[].route` is what says which is which.

- A `localparam`/`parameter` may now have an **unpacked-array typedef** as its type
  (`typedef int a_t [0:2]; localparam a_t P = '{1,2,3};`), including the package,
  package-scoped (`pk::a_t`), interface-body and ANSI-header spellings, dimensions
  written on the typedef and on the name together, 2-D typedefs, `[N]` size dims, a
  dim that names a parameter, and packed/`real`/`signed` element types. A header
  default of that type takes an override (`#(.P('{7,8,9}))`). A `string` element, a
  module-body overridable `parameter`, and an interface/program HEADER array
  parameter stay refused, each for the same reason its explicitly-dimensioned twin
  is refused.


- **A type parameter can be overridden with an array type.**
  With `typedef logic [15:0] b_t [0:3];`, `m #(.T(b_t)) u();` was refused outright ("an integral
  type as the type parameter override"), where both reference simulators run it and answer
  `$bits(T)` 64 and `$size(v,1)` 4. The override now carries the element width *and* the array
  bounds together, so `$bits`, `$size`, `$low`/`$high` and the element addresses all follow it —
  including an override with different extents (`[0:7]`), different bounds (`[1:4]`), the `[N]`
  spelling, a package-scoped type, two dimensions, and the positional `m #(b_t)` form. A 95-cell
  comparison against both reference simulators fixed 28 cells and changed nothing that already
  worked.

  What an override still cannot change is the NUMBER of dimensions: a module's declarations of `T`
  are shaped once, when the module is read, so an override that adds or drops a dimension is
  reported rather than silently mis-shaped. Dropping one is the existing fatal; adding one is now
  an error naming `T` and what is wrong with it.

- **`$bits` of a type parameter that carries array dimensions.**
  With `typedef logic [7:0] a_t [0:2];`, `$bits(T)` inside `module m #(parameter type T = a_t)`
  was two errors (`undeclared net/variable T`, then `$bits argument shape unsupported`). It is
  now the element width times every dimension — 24 here, 32 for a 16-bit element, 48 for a
  two-dimensional typedef — matching both reference simulators. The answer is an expression, not
  a number, so it still follows an override of the element width. The body-`parameter`,
  `localparam type` and package-scoped (`pk::a_t`) spellings all answer, and so does
  `localparam int W = $bits(T);`.

- **A type parameter can default to an unpacked-array typedef.**
  `typedef logic [7:0] a_t [0:2]; module m #(parameter type T = a_t) (); T v;` was a parse error;
  the typedef's dimensions now reach every declaration of `T` — a variable, a port, a
  function/task formal, `foreach`, `$size(v,1)` — so `$bits(v)` is 24 as in both reference
  simulators. The `localparam type` spelling and a package-scoped default (`parameter type
  W = pk::pa_t`) work the same way. An instance OVERRIDE of such a parameter stays refused, and
  loudly: the width channel an override travels on cannot carry dimensions, so an override that
  silently kept the default's dimensions would report a wrong `$bits`. A cast `T'(…)`, `$bits(T)`
  on the bare type name and a function RETURN type of that type also stay refused.

- **A tf-port formal can be spelled with an unpacked-array typedef.**
  `typedef logic [7:0] a_t [0:3]; function int f(input a_t v);` was a parse error; the typedef's
  dimensions now ride onto the formal the same way the explicit spelling
  `input logic [7:0] v [0:3]` writes them, so the two build the same port. Both binders (the ANSI
  port list and the non-ANSI formal declaration), every direction (`input` / `output` / `inout` /
  `ref`), a bare comma continuation (`input a_t v, w` gives `w` the array type too), the `[N]` size
  form, a multi-dimensional typedef and the package-scoped `pkg::a_t` spelling. Dimensions on BOTH
  the typedef and the declarator stay refused — the two reference simulators disagree about the
  resulting dimension order — which is the same refusal a declaration already gives.

### Fixed

- **A non-overridable type parameter keeps its declared range.** `localparam type L = logic [8:1];
  L u;` read `u[1]` as bit 0 and `$low(u)` as 0 where both reference tools read bit 1 and 1; a
  `localparam type` as a packed-struct member was a parse error; a compilation-unit-scope
  `parameter type` was right only when a package preceded it. A non-overridable type parameter of a
  concrete type whose bounds fold now registers those literal dims. The overridable `parameter type
  T = logic [8:1]` and a `localparam type` over overridable header parameters still register
  `[T$w-1:0]` (ROADMAP §2).

- A select INTO an element of a queue / dynamic / associative array whose element has two or more
  packed dimensions (`t q[$]; q[0][1]`, `q[0][5:2]`) was a silent bit-select of the flat element; it is
  E3009 now. `defparam u.T$w = …` (and the `T$s` / `T$d…` / `T$p…` carriers) silently reshaped a type
  parameter; the target is refused. Packed dims written before the name of an unpacked-array typedef in
  an ANSI port (`input u_t [2:0] a`) are refused (IEEE §7.4.1; both oracles reject the design).
- **A `signed` qualifier written on a `time` declaration is now honoured.** `time signed k = -8;`
  read as unsigned everywhere, so `k/2` printed 9223372036854775804 and `k < 0` printed 0 where both
  reference tools print −4 and 1. Every place a `time` can be declared carries the qualifier now — a
  module variable, a block-local, a function or task formal in either port form, a function return
  type, a typedef, a package variable, an unpacked-array or queue element, a class property and a
  static or automatic subroutine local — and every consumer reads it signed, including division,
  modulus, arithmetic right shift, multiplication, comparison, `%0d` rendering and sign extension
  into a wider vector. A plain `time`, `time unsigned` and the nine other qualified kinds are
  unchanged, and so are `$time` and delay expressions: a negative `time signed` used as `#(d)` still
  waits the unsigned value, exactly as both reference tools do. `parameter time signed T` is still a
  parse error.

- **A static function's body now computes at the width it returns into.**
  `function [31:0] f; f = a * b;` with two 8-bit operands returned `00000001` — the product was
  computed at 8 bits and widened afterwards, losing the carry — where both reference tools return
  `0000fe01`. The same was true of `+`, `**`, `<<`, unary minus and `~`, of a parenthesised
  sub-expression, of an assignment to a body-local variable with its own declared width, and at every
  return width (9, 16, 32, 64 bits). Marking the function `automatic` was the workaround and is no
  longer needed; those bodies are unchanged. Positions the standard keeps self-determined do not
  widen — a shift amount, a `**` exponent, comparison and reduction operands, concatenation members
  and the inside of a size cast — and an expression that mixes in a `real` value keeps the real
  rules, on the target side and on the operand side: `f = a * b + r;` still converts the integer
  product at its own width. A `$signed(...)` or `$unsigned(...)` operand, and a call used as an
  operand, are still computed at their own width.

- **A package function or task called as `pk::g()` no longer merges same-named variables declared in
  sibling blocks of its body.** Two blocks of one package routine each declaring `int x` shared a
  single variable when the routine was reached by its package-scoped name, so a body that should
  print 44 printed 88 (and 132 with three such blocks). Importing the routine first was the
  workaround. The scoped spelling now behaves like the imported one everywhere it can appear — in a
  process, a continuous assignment, an `always_comb`, a `generate` branch, a class method and an
  interface body, per instance and per call site — and a package routine that calls a sibling routine
  of the same package is covered too, whether it was imported or scoped. A module's own routine of
  the same name, a routine imported from another package, and a module variable that happens to share
  the name are unaffected. Two shapes are still open on this spelling: a routine reached this way is
  not checked for a variable read outside the block that declares it (the imported and module
  spellings refuse that), and a scoped call whose callee holds a block-local is still refused.

- **A block-local variable no longer overwrites an imported package variable of the same name.**
  After `import pk::*`, a `begin integer pv; pv = 99; end` inside a process wrote the package's own
  `pv`, so `pk::pv` read 99 instead of 5 — and because an imported name is an alias to the package's
  storage, the damage left the module: another module importing the same package saw 99, two
  instances of the writer overwrote each other, and a continuous `assign w = pv;` carried the wrong
  value out. Both reference tools keep the two variables apart, and vita now does, in a module
  process and in an interface body, for wildcard and explicit imports, in `always_ff` and
  `always_comb`, in nested, unnamed and generate-scoped blocks, and per instance. Three shapes that
  used to be refused now run and give the reference tools' answer: reading or writing the bare name
  AFTER the block (it is the import again), an `automatic` block-local of the name, and the
  read-before-assign and width-mismatch refusals, whose real collision was the import. `static` in
  that position is still a parse error, and a package `real` or `string` variable is still refused.

- **An ascending or offset constant used as a module parameter override now keeps its declared
  width — and its value.** `localparam logic [0:35] PA = 36'hFEDCBA987;` passed as `#(.P(pk::PA))`
  bound 32 bits and silently truncated the value to `edcba987` (`-305419897` as a signed decimal)
  where both reference tools bind 36 bits and `68414056839`. Any constant declared ascending
  (`[0:35]`, `[4:39]`) or with a non-zero low bit (`[39:4]`, `[7:7]`) was affected, in a package or
  in a module, as a `parameter` or a `localparam`, through the package-scoped name, a wildcard
  import, an untyped alias, every override channel and a size cast (`40'(pk::PA)`), at every width
  measured from 6 to 100 bits and for signed as well as unsigned constants. Selects of such a
  constant (`pk::PA[0:3]`), range bounds and concatenations were already positionally correct and
  are unchanged. A reduction of such a name in a range bound (`wire [(|pk::PA)+2:0]`) and a
  concatenation used as a whole override are still refused.

- **A bare `$bits`, `$clog2` or `$rtoi` call used as a whole parameter override now binds a 32-bit
  result.** `leaf #(.P($bits(x)))` onto `parameter P = 1'b0` bound ONE bit and printed `0` where both
  reference tools print `bits=32 val=8`; the width it bound was the child default literal's, so a
  `parameter P = 4'd0` default bound 4. It applies to every call whose argument is a variable, a
  wire, a typedef'd or packed-struct object, a concatenation or a nested call — `$bits({x,x})`,
  `$clog2($bits(x))`, `$rtoi(2.9)` — through named, positional, `defparam` and interface-instance
  overrides, through a forwarding chain to a grandchild, and with the call parenthesised. A
  parameter declared with a type or a range already took its own width and still does. Calls whose
  VALUE the constant folder cannot compute (`{$bits(x)}`, `$bits(x[3])`, and the `$size` / `$high` /
  `$low` / `$left` / `$right` / `$increment` family) are still refused, as is `$signed` / `$unsigned`
  of a variable.

- **A static local with an initializer inside a task or function now initializes once, not on
  every call.** `function int f; int c = 100; c = c + 1; return c; endfunction` called twice returned
  `101 101`; both reference tools return `101 102`, and vita now does too — on a hierarchical call, in
  every function, in a labelled or loop-body block inside the routine, per instance, and through
  recursion. An `automatic` routine still re-initializes on every call, as it must. Two shapes keep
  the previous per-call behaviour on purpose and are recorded: an initializer that reads one of the
  routine's own arguments (the reference tools disagree with each other or refuse it) and one that
  reads a module-level net (the reference tools split on the value).
- **Same-named block-locals in a package task or function are separate variables.** A `task` declared
  in a `package` with `begin int x = 44; … end begin int x; … end` printed `A=44 B=44`; both reference
  tools print `A=44 B=0`, and vita now does, for static and `automatic` routines, functions in a
  continuous assign, and every import spelling except a scoped call with no import (`pk::t()`), which
  is still recorded as open. A nested outer/inner pair with an initializer-free inner is now refused
  (E3009) the way the same shape declared in a module already was.
- **An outer-scope signed name read from inside a generate block keeps its sign in an untyped
  `localparam`.** `localparam L = g - 20;` inside `generate for (g …)` printed `4294967276` and
  `localparam K = S8 >>> 1` (with `parameter signed [7:0] S8`) printed `255`; both reference tools print
  `-20` and `-1`, and vita now does. Typed declarations (`localparam integer`), the same expressions at
  module scope, range bounds, part-selects and instance overrides were already right and are unchanged.

- **An integer-returning system function is signed in a constant expression.**
  `localparam W = $clog2(300) - 20;` printed `4294967285` where both reference tools print `-11` —
  the bits were right and only the recorded signedness was wrong, so `$signed(W)` already printed
  `-11`. `$clog2`, `$bits`, `$rtoi` and the dimension queries (`$size`, `$high`, `$low`, …) now
  record a signed 32-bit result, which fixes `-`, `*`, `/`, `%` and unary `-` over them at every
  width, a constant ternary, a comparison against the parameter at runtime, a package constant, a
  header default, and the BRANCH a `generate if (W < 0)` selects. `$unsigned`, `$signed`,
  `$countones` and a `signed'(e)` cast in a constant expression are still refused, unchanged.

- **A genvar, an integer-returning system function and a `pkg::`-scoped constant are certified
  declared widths** in an override source and in a derived `localparam`: `leaf #(.P(Q << i))` inside
  a `generate for`, `localparam A = $clog2(300); localparam W = ~A; logic [(W[15:8])+8-1:0] v;`,
  `#(.P(~pk::PW))` and `#(.P(pk::PW + 1))` all bind at the width both reference tools bind instead
  of falling back to the leaf's own default width. A genvar is a signed 32-bit integer
  (IEEE 1800 §27.4). The same leaves now fold in the >64-bit constant domain, where a shift, a
  select of the genvar or a division used to be refused as "no constant-fold arm".
- **A 2-state type parameter coerces a subroutine's LOCAL variables too**: with `T` overridden to
  `bit [7:0]`, a task, `automatic` task or function local of type `T` reads `00000000` rather than
  `xxxxxxxx`, as in both reference tools, and `$typename` agrees with the coercion.
- **A `localparam` derived from a parameter forwards at its own width** (`localparam R = ~Q;
  leaf #(.P(R))`, also `Q + 1`, `Q << 1`, `{Q, Q}`, `-Q`, a ternary, a bare alias, a second
  derivation level, a `generate` scope, and every override channel). It used to bind at the leaf's
  own default width, truncating the value when that default was narrower. A 64-bit product or sum
  in an untyped parameter that overflows i64 now folds at 64 bits instead of being refused.
- **A `pkg::`-scoped constant as an override source binds at its declared width and value**
  (`leaf #(.P(pk::PW))`, `defparam`, a forwarded level, an enum label), as the wildcard-imported bare
  spelling already did; `40'(pk::PW)` and `pk::PW | pk::PZ` fold at the declared width too, and a
  >64-bit package constant is no longer refused as "not a constant".
- **`E3001` now covers every two-process driver shape both reference tools reject**: a variable
  written by `always_comb` or `always_ff` and also by `initial`, `always`, `final`, another
  `always_ff`, a continuous `assign`, `force` or a procedural `assign` (IEEE §9.2.2.2 / §9.2.2.4;
  verilator `MULTIDRIVEN`, xcelium `*E,MULAXX`). Only whole-variable writes count — `mem[a]`,
  `s.x`, `w[1]` on either side stay silent, as in verilator. The existing initializer +
  `always_comb` error is unchanged.
- **A `/*` inside a `//` filelist comment is text.** Comments are stripped in source order, so
  `// lint glob: tb/*.sv` no longer opens a block comment that eats the rest of the list. When a
  filelist expands to no source at all, `E0001` names the filelists it read.
- **A singleton generate scope is spelled `label` everywhere**, not `label[0]`: runtime
  diagnostics (`W4029` and the like), `--probe` paths, `trace.jsonl` and the VCD `$scope` now use
  the same spelling as `%m` and the `[in …]` context. Loop iterations keep their index.
- **A block-local that shadows a module net no longer writes the module net when the same name is
  declared again in a nested block.** With `int s;` at module scope and `begin : outer int s; begin :
  inner int s; … end s = 8'h41; end`, the outer assignment landed on the module `s` (`MOD=41` where
  both reference simulators print `0`). Twelve shapes — two and three levels, `string`/`logic`
  shadows, unlabelled blocks, `always`/`fork`/`for` bodies, a shadowed output port, and the same
  thing inside an interface — now keep each block's own variable; two nested shapes that were refused
  before now run and match both simulators.
- **An override value onto an untyped parameter is no longer cut at the default's width.**
  `#(.P(33'h1_0000_0003))` onto `parameter P = 1` reported `$bits(P)` 33 but the value `3`; the cut
  was at the default initializer's width (8 on `parameter P = 8'd1`). Every spelling — literal,
  named, concatenation, positional, signed, a package constant, and `defparam` (which lost the width
  too) — now binds the whole value, and a 65-bit override binds whole instead of exiting 0 with a
  truncated value.
- **Forwarding an overridden untyped parameter carries the override's width.** In
  `mid #(parameter Q = 8'd1)` overridden `#(.Q(4'd3))`, `leaf #(.P(~Q))` bound 32 bits where both
  reference simulators bind 4; `Q`, `Q+1`, `{Q,Q}`, a signed/positional/`defparam` override, and a
  three-level chain all follow the override now, and `{Q,Q}` on a 64-bit override (128 bits) runs
  instead of being refused.
- `run.json`'s `subroutines` object reported **wrong call-site counts for any design containing a
  class**. Class methods are reserved before module subroutines and were minting a FuncId without
  filing their route-census key, which shifted every module subroutine's key by the class-method
  count: two counts could be SWAPPED — a hot routine reporting `0`, documented as "declared and
  never called", while a never-called one reported the other's 3 — or both dropped in silence.
  Declaring a single class method, without ever instantiating it, was enough.
- An **override expression whose leaf is a named parameter** now binds at that name's DECLARED
  width, not at 32. `parameter [7:0] W8 = 8'd7;` passed as `#(.P(~W8))` bound a 32-bit
  `fffffff8`; it is now the 8-bit `f8` both reference tools produce — a WIDTH and, for `~ - / % *`
  and `?:`, a VALUE change. 71 of 144 measured cells move; the named, positional, `defparam` and
  wildcard-imported-package spellings all move together, as does a name read from inside a
  `generate` block. A name whose width is value-inferred rather than declared still keeps its
  pre-existing answer.

- **A parameter override now binds its OWN type, not the declaration's default.** For an
  untyped, unranged parameter, IEEE 1800 §6.20.2 gives the parameter the range of its final
  override value. `module sub #(parameter P = 1)` overridden with `#(.P(~8'h5A))` bound
  `ffffffa5` at 32 signed bits where both reference tools bind `a5` at 8 unsigned, and
  `#(.P(-64'd1))` bound 32 bits for a value that needs 64. Every operator-topped override was
  affected — `~`, unary `-`/`+`, and every arithmetic binary — through every channel
  (`#(.P(e))` named and positional, `defparam`, an instance array, a generate-scope instance
  and an interface instantiation). The value moves with the width, because truncation does
  not commute with `/ % >> >>>`: `#(.P((8'hFF * 8'h02) >> 4))` was `31` where both tools say
  `15`.
  Two shapes deliberately keep the previous answer and are recorded as open: an override
  whose expression names a parameter (`#(.P(W + 1'b0))`), and one wider than 64 bits
  (`#(.P(~128'd0))`).

- **A `signed` keyword on a parameter declaration survives an override.** IEEE 1800 §12.2.1:
  a sign specification with no range keeps that sign and takes only the *range* from the
  override. `parameter signed R = 1` printed `165` for `#(.R(8'hA5))` where both reference
  tools print `-91`, and one declaration could report two different signs depending on which
  override channel bound it. The sign changes the value, not only the report — `%0d`, a
  comparison, `>>>` and `/` all move with it.
  A `parameter unsigned` overridden by a *signed* value is still reported signed; the
  declaration does not currently record which of the two keywords was written.

- **A `time` parameter is 64 bits unsigned because it is declared so.** `localparam time A =
  8'd5;` reported `$bits` 8 and `localparam time B = -8'sd2;` printed `-2`, where both
  reference tools report 64 and `18446744073709551614`. The width had been taken from the
  initializer literal, so one declaration could even answer two different widths in a single
  run — 16 in an overridden instance and 32 in an un-overridden one. `localparam time T =
  R*2.0;` over a `real` was rejected outright and now binds `5`, as both tools do.

- **A block-local declared in an `interface` body now behaves as it does in a module.**
  `interface ifc; integer b; … begin integer b; b = 7; end` wrote the interface's *member*
  `b` — `OUTER b=7` and `u.b = 7` at exit 0, where both reference tools keep `99` — and a
  non-colliding block-local (`begin int x; … end`) was refused with `undeclared
  net/variable`, which also took down any `foreach` in the same body. Both are fixed: named
  blocks, `always` blocks, `for` bodies, sibling blocks reusing a name, and multiple
  instances of one interface all now answer exactly what the identical body in a `module`
  answers. A block-local referenced outside its declaring block is refused on the interface
  path with the same diagnostic the module path already gave, rather than silently reading
  the inner declaration.

- **A constant parameter initializer now computes at its own width, not at unlimited
  precision.** `localparam K = (8'd200 + 8'd100) >> 1;` bound `96` where both reference
  tools bind `16`: the sum was folded without a width and only the finished result was
  masked, which is the same answer for `+ - * << & | ^` but not for `/ % >> >>>`, where
  the discarded high bits are the ones that decide it. Reported `$bits` was already
  correct, so only the value moved. The same fix corrects `%`, `/` and `>>>` over a
  64-bit unsigned declaration at module scope (they lost the sign), a negative
  intermediate such as `(8'd10 - 8'd20) >> 1` (previously an error), and the case where
  the wrapping operator sits *below* a benign one (`((8'd200 + 8'd100) >> 1) + 8'd0`).
  A parameter whose initializer names another parameter, or mentions an operand wider
  than 64 bits, keeps its previous value — those two are deliberate limits, not
  oversights. ⚠️ Wrapping in a *wider* operation still changes the value, and that is
  the language: `+ 0` makes the expression 32 bits (IEEE §11.6.1), while `+ 8'd0` does
  not.

- **A context-determined operator over a reduction is no longer refused in an untyped
  parameter.** `localparam R = ~(|4'b1010);`, `(|4'b1010) << 2` and `-(|4'b1010)` were
  elaboration errors; they now bind `0`, `0` and `1` at one bit, which is what both
  reference tools bind, at every binder (module `localparam`, module-body `parameter`,
  an ANSI header parameter, a `package` constant and inside `generate`). The `generate`
  spelling also stops emitting four follow-on `undeclared net/variable` errors.

- **`foreach` now works inside an `interface` body.** The identical loop was correct in
  a `module` and produced nine errors in an `interface`, including a misleading
  "enum method `v.first` is unavailable" on a design containing no enum. Single-index,
  multi-dimension (`foreach (q[i,j])`) and nested loops all work, as do interfaces under
  a `generate`, parameterized interfaces and `modport`s. A *user-written* block-local
  declaration in an interface body (`begin int x; … end`) is still refused, and refusing
  it also re-refuses any `foreach` in the same body — see docs/ROADMAP.md §3.b.

- **Procedural delays now accept a time literal the module's time unit cannot hold.**
  `#(2500ps);` under `` `timescale 1ns/1ns `` was an elaboration error where both
  reference tools delay 3 ns; the same held for `#(2.5ns)`, for `#(3ns)` under a
  10 ns unit, and in every procedural lane — a statement delay, a statement prefix,
  an intra-assign `=`/`<=`, a task body, `always`, a `fork` arm, `repeat` and `for`.
  Structural delays (`assign #(…)`, a net or gate delay) already handled these.
- **A procedural delay that divides a time literal no longer truncates.**
  `#(3ns / 2)` under `` `timescale 1ns/1ns `` delayed 1 ns silently, at exit 0,
  where both reference tools delay 2 ns; `#(5ns / 2ns)` and `#(7ns / 4)` were the
  same. These ran with no diagnostic, so a testbench built on them shifted in time.
- **An untyped parameter whose value is an expression now takes that expression's
  own width** (IEEE Table 11-21) instead of a 32-bit minimum. `localparam E = ~8'h5A`
  printed `ffffffa5` where it is `a5`; `8'hFF << 8'd9` kept bits that shift out;
  `2'd3 ** 4'd10` answered 59049 where it is 1; and `8'h5A > 8'h01` was 32 bits wide
  where a comparison is one. **This changes values**: an untyped `localparam` whose
  `+`, `-` or `*` overflows its operands now wraps at the operand width
  (`localparam Q = 8'd200 + 8'd100` is 44, not 300), and `parameter A = 1 << 32` is
  0, not 4294967296. Declare a width (`localparam [31:0] Q = …`) to keep the wider
  value.


- **A delay written in a unit finer than the design's precision is a delay, not no delay.**
  `assign #(2500ps) y = a;` under `` `timescale 1ns/1ns `` propagated immediately, at exit 0, with
  no diagnostic — both reference simulators delay 3 ns. So did `#(1500ps)`, `#(500ps)`,
  `#(2500ps + 1000ps)`, the same values in `fs` under a `1ns/1ps` design, and all of them on a net
  declaration, a gate primitive and the rise/fall form. 26 of 102 measured cells were wrong and are
  now right; none that were already right changed.

  The rounding rule this needed is not the one the surrounding code used, and measuring separated
  two cases that look alike: a REAL literal keeps its fraction until the whole expression is summed
  (`#(2.5ns + 2.5ns)` is 5 ns, not 6), while a literal whose UNIT is finer than the precision is
  rounded where it is written (`#(1250fs + 1250fs)` under `1ns/1ps` is 2 ps, not 3). A genuinely
  sub-precision delay such as `#(2.5ps)` under `1ns/1ns` still rounds to nothing, exactly as both
  reference simulators do.

  The procedural spelling `#(2500ps);` is still refused rather than run; it reaches a different,
  shared evaluator and is tracked separately.

- **A bit or part select of a parameter now reads a negative index as out of range.**
  `localparam logic [7:0] K = 8'b1010_0101; K[-2'sd1]` printed `0` — the bit at index 3 — where
  iverilog reads `x`; `K[3'sd7]` printed `1` for the same reason. A narrow signed index was read as
  though it were unsigned whenever the parameter's range starts at 0, so the select silently landed
  on a real bit instead of off the end. The same was true of an `int` parameter, an untyped one, a
  package-scoped one, a generate-scoped one, an overridden one, the `-:`/`+:` forms, and a
  multi-dimensional packed net's inner select. 20 of 72 measured cells were wrong and all 72 now
  agree with iverilog.

  ⚠️ The defect is only visible where the unsigned reading happens to land inside the container, so
  it hid at most index widths: on an 8-bit parameter only widths 2 and 3, on a 64-bit one widths 2
  through 6. Unsigned indices are deliberately untouched — `K[2'b11]` reads bit 3 in every tool.

- **A time literal inside an expression is a delay, not no delay.**
  `assign #(2.5ns + 1ns) y = a;` propagated immediately, at exit 0, with no diagnostic, where
  both reference simulators delay 3.5 ns. So did a parenthesised `#((2.5ns))`, `#(2 * 2.5ns)`,
  `#(2.5ns / 2)` and the same values on a gate primitive or a net declaration. Two further
  surprises came out of measuring it: the class is not "a REAL time literal" — `#(2500ps +
  1000ps)` contains no real at all and was equally silent — and the integer fold did not merely
  decline these, it answered some of them **wrongly**: `#(3ns / 2)` was 1 ns where a delay, being
  a magnitude, is 1.5 ns. A remainder is a magnitude too, so `#(5ns % 3ns)` under a `10ns/1ns`
  header is now 2 ns rather than no delay.

- **A bit or part select of a plain `[N:0]` vector reads a negative index as negative.**
  `logic [7:0] pv; pv[-2'sd1]` read bit 3, and `pv[3'sd7]` read bit 7, where the reference
  simulator returns `x`; a signed net index (`logic signed [1:0] s = -1; pv[s]`) and a
  part-select base (`pv[3'sd7 -: 2]`) did the same. A vector whose declared low bound is not
  zero was correct all along, because only the zero-low-bound path skipped the sign. Note the
  shape of the bug: it was visible only where the unsigned reading happened to land inside the
  vector — widths 2 and 3 on an 8-bit net, 2 through 6 on a 64-bit one.

- **A delay written as a real time literal is no longer dropped.**
  `assign #(2.5ns) y = a;` — and `#(3.0ns)`, and the same value on a gate primitive, a net
  declaration and the rise/fall pair `#(2.5ns, 1ns)` — propagated with NO delay at all, at exit 0.
  It now delays what both reference simulators delay. Note the rounding both of them apply: a
  fractional delay is rounded at the module's **precision**, on the finished value. (An earlier
  version of this note said "time unit" and gave `#(25ns)` under a `10ns/1ns` header as 30 ns;
  both were wrong. Re-measured at 1 fs, that delay is 25 ns in all three tools — the `$time`
  probe behind the old claim rounds to the time unit and was reading its own rounding.)

- **A delay written as a negated sized literal fires when it should.**
  `assign #(-4'd1) y = a;` is a self-determined value read as unsigned — 15 ticks — and vita was
  computing a 32-bit negation instead (4294967295 ticks), so the assign never fired at all inside
  a normal run. `#(-8'sd1)` is 255 the same way. The unsized spelling `#(-1)` is unchanged.

- **An array word read through a constant-driven wire index is read through.**
  `wire [1:0] k; assign k = 2'd1; assign c = m[k];` read in the same time step as a write of
  `m[1]` returned the previous value, where both reference simulators return the new one. A net
  whose only driver is one undelayed constant continuous assign is now treated as the constant it
  is, so `c` renames `m[1]` exactly as the literal spelling does — including through a chain of
  such names, and for the `m[k][7:0]` select spelling. An index that is written procedurally,
  driven through a delay, driven by a gate, or held by `force` still computes.

- **A full-range part-select of a constant array word is read through, like the word itself.**
  `wire [7:0] c; assign c = m[1][7:0];` followed by a procedural write of `m[1]` in the same delta
  read the value the net held BEFORE the write, while the identical `assign c = m[1]` beside it read
  the new one. The observable was not always an `x`: after a later write of the source the reader saw
  the previous definite value, and over a 2-state `bit` array a definite `0`. Every element geometry
  moves together — a non-zero packed LSB, a non-zero array base, `[0+:8]` and `[7-:8]`, `logic` /
  `bit` / signed / `integer` / 32-bit elements, a two-link alias chain, and a copy beside an all-`z`
  driver. A RUNTIME index (`m[k]`) is deliberately unchanged: the reference simulators disagree about
  it, and one of them disagrees with itself.

- **`run.json` says which of your functions and tasks became a frame call** (`--obs-dir`, no other
  flag). The new `subroutines` object gives one row per subroutine — `module`, `name`, `kind`,
  `route` (`frame` / `inlined`) and `sites`, the number of call sites lowered under that route —
  plus a `counts` header. It is a static property of elaboration, so it is deterministic and needs
  no profiling run. This is the half of a call-tree profile that a profile cannot supply: an inlined
  subroutine leaves no call node, so it shows up as 0 calls, and 0 reads as free. Some routes are
  not guessable from the source — `function int f` is framed and its `function logic [31:0] f` twin
  is inlined, because `int` is 2-state and the frame return slot is what coerces x/z to 0. Class
  methods and hierarchical calls (`u1.f(x)`) are not counted, and the file says so.

- **`corpus-runner run` reports the front-end / executor split**, one line per workload below the
  grade table: `elab 0.022s  sim 3.817s  (1% front end)`. It comes from a separate `--obs-dir` probe
  run, so the timed rounds — and the wall times pinned in `docs/study/03-workload-corpus.md` — are
  unchanged. A single median wall time hides a regression in one phase behind an improvement in the
  other, which is exactly what happened between `v0.2.0-49` and `v0.2.0-100`.

- **`$bits` of an unpacked-array typedef name and a non-ANSI port of that type**:
  `typedef logic [7:0] a_t [0:3];` now answers `$bits(a_t)` = 32 (64 for a 2-D one, and through a
  chained alias), and `module sub(i, o); input a_t i;` binds the array. `$bits` of a `[]`, `[$]` or
  `[string]` typedef stays refused — the two reference tools disagree or crash on it.
- **A parameter declared with a negative low bound reads its declared range**: `localparam logic
  [3:-4] A = 8'h3C;` makes `A[3:0]` the top nibble (`3`), `A[-1]` bit −1, and `{A[3:0], A[3:0]}`
  `33` — the answers both reference tools give. Selects in a concatenation used to read the stored
  bits positionally (`cc`), and a bare select or a bit-select was refused outright. Range bounds
  (`wire [A[3:0]:0]`) and replication counts follow, as do the package, scoped, overridden,
  generate-scope and hierarchical spellings of the declaration.

- **Unpacked-array typedefs** (IEEE §6.18): `typedef logic [7:0] a_t [0:3];` is accepted and its
  dimensions reach the declaration — as a module variable, an ANSI module port (input or output), a
  package or `$unit`-scope type, a block-local or generate-scope declaration, a declaration
  initializer `= '{…}`, a chained alias `typedef a_t b_t;`, and with dynamic (`[]`), queue (`[$]`) or
  associative (`[string]`) dimensions. Previously the `[` after the typedef name was a parse error.
  Still rejected, each with its reason named: the type as a function return type, a subroutine formal,
  a `parameter`, a `parameter type`, an enum base, a packed-struct member, a numeric cast `a_t'(e)`,
  and dimensions written on BOTH the typedef and the declarator (the two reference tools disagree
  about the resulting dimension order).
- **A select of a parameter whose declared range does not start at zero folds in a concatenation**:
  `localparam logic [11:4] A = 8'h3C; localparam L = {A[7:4], A[7:4]};` is `cc`, not `33` — the
  select is read against the DECLARED range, as it already was outside a concatenation. Ascending
  declarations (`[0:7]`, `[4:11]`), the indexed spellings (`[7 -: 4]`, `[4 +: 4]`), replication
  counts, range bounds and an element of a constant array parameter (`A[1][7:4]`) all follow. A
  select reaching outside the declared range now reports `x` for those bits (it used to read whatever
  sat at that position in the stored value).

- **Package and module functions in constant contexts** (IEEE §13.4.3): a function
  declared in a package — imported with `import p::*`, `import p::f`, or called as `p::f(…)` —
  or in the module itself now folds in a header parameter default (`#(parameter int X = dbl(W))`),
  a `localparam`, and a declared range bound (`logic [dbl(W)-1:0]`). The body is evaluated in the
  package's own scope (its constants and sibling functions; a module-local function of the same
  name shadows a wildcard import per §26.3). A call in a range bound that does not fold to a
  constant is now rejected loudly (it used to declare a silent 1-bit net).
- **`%m` inside a class method names the class's instance** (IEEE §21.2.1) when the method is
  called from a process in a generate block, through a task frame, or from a named block / fork:
  `top.u1.C.show`, never the calling scope `top.u1.gi.C.show`. The `[in …]` context of a
  `$error` inside the method follows the same rule. Carried by a new per-process entry in the
  staged `.velab` trailer — artifact **format_version 31** (older `.velab`/`.vu` are refused
  loudly at the header gate; regenerate with `vcmp`/`velab`).
- **Copy nets that differ in declared sign, and full-range part-select copies, read through**
  (ROADMAP §2 🆕 I): after a process's own write of `v`, a read of `wire signed [7:0] c;
  assign c = v;` sees the fresh value with the copy's own sign (`r = c` → 4294967295, matching
  iverilog and verilator), an unsigned copy of a signed net reads 255, and `assign f = v[7:0]`
  is treated as the whole-net copy it is. Partial slices, widening and truncating copies stay
  computed (the oracles disagree there).
- **Type parameters** (`parameter type T = logic [7:0]` / `type T = int` / `localparam type`,
  IEEE §6.20.3) on a module or interface header, in a body and at the compilation-unit scope,
  for the integral vector subset (`logic`/`reg`/`bit` with one packed range, the 2-state atoms,
  `time`, an integral vector typedef, another type parameter): `T` declares variables, ports,
  struct members, function formals and returns, `typedef T u_t;`, `T'(e)`, `$bits(T)`; an
  instance overrides it by a type (`.T(logic [15:0])`, positional, a typedef, `pkg::t`, a
  pass-through `.T(T)`). An override may change the width; one that changes the type's
  signedness or 2-state kind is refused loudly. A struct / enum / union / real / string / class
  or multi-dimensional type parameter is a parse error. Also: `$bits(t)` and `t'(e)` on a module
  typedef whose range names a header parameter now fold per instance.
- **Compilation-unit-scope declarations** (IEEE §3.12.1): a `typedef` (vector, atom, chained, packed
  struct / union, enum), a `localparam` / `parameter` (a unit `parameter` is a localparam), a
  `function` or a `task` written before the first `module` is visible to every module, interface,
  package and class that follows it in the file; a module's own declaration of the same name (a
  port, net, constant, enum label, instance, …) and a name it imports from a package shadow it. Still loud: `$unit::t`, a declaration after its first use, an unpacked-array typedef, a
  unit-scope variable or net.
- **A packed-struct member sized by an overridable parameter**: `typedef struct packed { logic
  [W-1:0] d; … }` with `W` a header `parameter` (a header-less module's body `parameter`, or a
  localparam derived from one) is laid out per instance — declarations, ports, packed and unpacked
  arrays of the type, member reads and writes, `arr[i].f`, `t'(e)` casts. A member sub-select,
  `$bits(T)`, a `'{…}` pattern, a union and a nested-member chain on such a struct stay loud.
  ibex_lockstep parses (ibex page 19 → 13).
- **Unnamed generate blocks are `genblk<N>`** (IEEE §27.6): `%m`, hierarchical references
  (`genblk1.v`, `top.genblk2[1].v`), instance paths and the VCD scope name the block; the number
  counts every generate construct in the scope, named or not, and an `else if` chain is one
  construct. A net declared in an unnamed block is no longer visible at module scope (both
  reference tools refuse that).

### Fixed

- **`$bits` of a typedef whose dimension names a `parameter` now folds, and follows the override.**
  `typedef logic [7:0] a_t [0:N-1];` made `$bits(a_t)` an elaboration error while the packed
  spelling `logic [N-1:0]` beside it worked. It now answers `element x every dimension`, as an
  expression, so two instances of the same module with different `N` each get their own width.
  A variable or subroutine formal that shares the type's name still wins, as it did before.
- **A package type's dimensions no longer bind in the module that uses it.** `pk::a_t` where the
  package wrote `typedef logic [7:0] a_t [0:N-1];` was an error at a use site that never imported
  the package — and, if that module happened to declare its own `N`, it silently sized the type
  from the WRONG constant (72 bits instead of 32). Both spellings now read the package's value.
- **`$bits` of a `real` or `realtime` parameter is 64, not 32.** IEEE 1800 section 6.12.1 makes both
  the IEEE-754 double. A real *variable* and the `pkg::P` spelling of the same parameter already
  answered 64, so one object had two answers; a net sized `[$bits(P)-1:0]` was silently half as
  wide as it should be. A range bound, a `localparam` initializer, a `generate if` condition and a
  constant-function body all moved with it.

- **A continuous assign with a hierarchical target no longer crashes.** `assign u1.x = v;` aborted
  with an internal `index out of bounds` panic (exit 101), in every direction — into a child
  instance, up into the parent, and onto the module's own net through its full path (`top.o`). A
  hierarchical part-select target (`assign u1.x[3:0] = 4'hb;`) and an array-element one
  (`assign u1.m[1] = …;`) crashed the same way. Both reference tools run all of these. A related
  case printed the wrong value rather than crashing: a fill literal on such an assign
  (`assign u1.x = '1;` onto a 12-bit target) sized to one bit. Also, a hierarchical continuous
  assign onto a `wire` was refused with a message that called it a "procedural hierarchical write";
  driving a wire is what `assign` is for, and it is now accepted. A *procedural* hierarchical write
  to a `wire` is still refused, as Icarus refuses it.
- **`$bits(pkg::T)` of a package type name folds** instead of reporting that `pkg::T` "does not name
  a package constant or variable". Every shape the bare-name spelling already answered now answers
  through the scoped one — unpacked array, scalar, packed array, packed struct and union, enum, and
  the integer atoms. The shapes with no agreed answer between the reference tools (a `real` or
  `string` alias, a dynamic array, a queue, an unknown name) stay refused.

- **Elaboration of a large design is no longer up to 3× slower than it was in `v0.2.0-49`.** A module
  of 20,000 `wire [31:0]` declarations elaborated in 0.078 s before and 0.228 s after; `biriscv` went
  0.0202 s → 0.0275 s. Nine constant-folding queries asked a literal only for its width or its
  signedness and got them by parsing the whole literal — five heap allocations per ask, for a value
  that was then dropped. Measured after the fix: the 20,000-declaration module 0.082 s, `biriscv`
  0.0218 s. Simulation timings and every output are unchanged.

- **A name whose innermost binding is a constant is no longer read or written as the outer object of
  the same name.** Inside `generate if (1) begin : g localparam int ROTA = 99;`, with a module-scope
  `logic [31:0] ROTA[0:3]`, the select `ROTA[1]` read the outer array's element while the whole-name
  read `ROTA` in the same `$display` correctly read 99; a packed outer array did the same, `$size`
  answered the array's size, and — worse — `ROTA[1] = …` silently stored into the outer array where
  both reference tools reject the program. A write through a name that binds to a constant
  (parameter, localparam, genvar, enum label) is now refused with that reason, which also covers the
  same shape on a scalar (`SC = 5;`, `SC[1] = 1'b1;`).

- **A runtime diagnostic's `[in …]` names the block it is in.** `initial begin : blk $error("boom");
  end` said `[in top]` and now says `[in top.blk]` — the same string the statement's `%m` prints, and
  the scope both reference tools report. Nested blocks, fork arms, `always` blocks and generate loops
  (`top.gl[0].ib`) follow; a singleton generate scope no longer shows the internal `[0]`
  (`[in top.g]`). The array-index (`E-RUN-RANGE`), `$readmem*` and `unique`/`priority` reports share
  that record and move with it.

- A procedural read of a whole-net copy (`assign c = v;`) after the reader's own blocking write
  of `v` now reads the fresh value when the read or the write is inside an `automatic` task or
  function the process calls, or when the copy is the call's actual (`tk(c, r2)`); it read the
  settle's stale value before.
- `%m` inside a class method names the class (`top.C.show`, `top.C.new`, with the body's own
  block labels), and the `[in …]` context of a runtime diagnostic raised inside a task, function
  or class method names the subroutine's declaring scope (`top.t`, `top.C.show`) instead of an
  internal storage prefix.
- **`%m` inside a function or task names the scope the subroutine is declared in** (IEEE §21.2.1):
  `top.t` for a module task called from a generate block, a generate loop, a fork arm, another task
  or at any depth of a recursion (was the caller's scope plus every frame on the call path —
  `top.gi.t`, `top.b.a`, `top.f.f.f`); the body's own named blocks are appended (`top.t.ib`);
  `$sformatf`, `$strobe` and `$error` inside the body agree. A class method still prints without its
  class name.
- **A copy of an array word with a negative-base, parameter, arithmetic or narrow-signed constant
  index reads through** after the writer's own write (`wire [7:0] c; assign c = m[-2];` on
  `m[-2:1]`, `m[P]`, `m[2-4]`, `m[4'sd14]`, `m[4'd14 + 4'd4 - 18]` — both reference simulators print
  the written value; vita printed `xx`).
- A `generate if … else` whose branches carry different labels named the taken else scope with the
  if label (`%m` printed `top.n` for `top.y`; `n.v` resolved, `y.v` did not).
- A procedural read, after the writer's own write, of a copy of a constant array word (`assign c =
  m[1];`) or of a copy beside an all-`z` constant driver (`assign c = v; assign c = 8'hzz;`)
  printed the stale value (`xx` / `00`) where both reference tools print the written one.

- **A property wrapped whole in parentheses**: `assert property (@(posedge clk) disable iff (rst)
  (a |-> b))` — the shape every lowRISC `ASSERT` macro expands to — parses and runs exactly as the
  unwrapped body (also `((…))`, `|=>`, `##1`, `inside`, an `else begin … end` action block, a
  named property, `assume property`). A group that is not the whole property (`(a |-> b) ##1 c`)
  stays a parse error; `cover property` with an implication stays loud.
- **A parameter wider than 64 bits read hierarchically**: `u.C` on `parameter logic [127:0] C`
  (also through a generate block, a nested instance, an interface, an instance override) in a
  display, arithmetic, a comparison, `$countones` or a continuous assign; a parameter declared
  wider than 64 bits whose value fits 64 (`logic [127:0] SMALL = 128'h7`) now reads at its declared
  width hierarchically (it printed 32 bits).
- **Elaboration system tasks** (IEEE §20.11): `$info` / `$warning` / `$error` / `$fatal` as a module
  item, also inside a generate branch (`if (W > 8) $fatal(1, "W too big");`), run at elaboration with
  constant arguments (`%d %h %b %o %s %c` at the parameter's declared width, `%m`); `$error`/`$fatal`
  fail elaboration (exit 1, no simulation). Codes I3006 / W3007 / E3004 / F3005.
- **`%m` in a `generate if` / `case` block** prints `top.g.blk` (was `top.g[0].blk`), a fork's own label
  (`F: fork`) is a scope segment, and elaboration diagnostics say `[in top.g]`. Known: the VCD scope
  is still named `g[0]`; an unnamed generate block adds no segment.
- **Packed dimensions after a typedef name**: `cfg_t [N-1:0] p`, `pkg::t [pkg::C-1:0] p` in an ANSI
  port or a declaration (a packed array whose element is the typedef; `p[i].field` reads the
  element's member), and a struct-typed port array's element member with a genvar or runtime index
  (`c[r].mode` in a generate loop) — the ibex_top_tracing and ibex_pmp shapes. Still loud: a non-ANSI
  `<type> [dims]` port, an atom typedef with dims.
- **`%m` inside a named block** now prints the block-label chain (`top.blk.inner`, a statement label
  `top.blk.L`, a fork child, a block inside a task or function, `$sformatf("%m")`, `$strobe`/`$monitor`
  registered in a block) — IEEE §21.2.1, as other simulators print. **Artifact format 29 → 30**: the
  staged `.velab` trailer carries the chains; old `.velab`/`.vu` files are refused at the header gate
  (rebuild them). Known: a `generate if` block still prints `g[0]`; an unnamed block adds no segment.
- **A statement label** `L: stmt` (IEEE §9.3.5): `L: assert (p) else …`, `L: begin … end`,
  `L: for (…)` with `disable L`, a label on any statement, inside a named block, a task, a function,
  an `always` — the shape every lowRISC `ASSERT_INIT` macro expands to. A block carrying both a
  statement label and a block label (`L: begin : M`) is a parse error. Known: `%m` inside a named
  block or a labelled statement prints the instance scope only.
- **A bit / part / indexed-part select and `$bits` of a hierarchical parameter** (`u.K[7:0]`,
  `u.K[0]`, `u.K[3+:2]`, `$bits(u.K)`, any width, a non-zero-LSB declaration), **`$bits` of a
  hierarchical net** (`$bits(u.n)`, `$bits(u.arr)`), and **a bitwise `& | ^` expression override of a
  parameter wider than 64 bits** (`#(.K(128'h… ^ 128'd3))`, `#(.K(PK & PJ))`). An untyped
  parameter overridden with a wide literal or such an expression takes the override's own width
  (§6.20.2). Still loud: a select of an ascending or value-sized hierarchical parameter, `$bits` of a
  hierarchical string, an override that carries past its operands' top bit (`~`, `+`, `<<`).
- **Multi-dimensional packed tf-port formals**: `function f(logic [15:0][3:0] shifts)` (and a
  typedef with packed dims, non-ANSI `input logic [1:0][3:0] a;`, task / function, `input` /
  `output` / `inout` / `ref`, a default value, a comma continuation) — element and part reads,
  element writes (`o[i] = …`, `a[1][3:2] = …`) and `$size` / `$left` / `$right` / `$low` / `$high`
  / `$increment` / `$dimensions` on the formal. Loud: a multi-dim packed formal that is also an
  unpacked array (`logic [1:0][3:0] a [2]`).
- **A based literal as a parameter value in a constant width**: `parameter int unsigned W = 32'd12;`
  (package / localparam / body `parameter` behind an ANSI header) then `logic [W-1:0]` as a
  packed-struct member width. The parameter must be 32 bits or wider; a truncated, x/z or
  over-64-bit literal, an expression and a narrower parameter stay loud.

### Fixed

- **`$bits` of a block-local or function-local variable that shadows an imported package constant**
  answers the local's width (it answered the constant's); `$bits` of an unpacked local array is its
  element width × count.
- **A part-select on a non-innermost packed dimension** (`logic [1:0][2:0][1:0] v; v[1][2:1]`,
  `v[1][1+:2]`, `$bits(v[1][2:1])`, the write `v[1][2:1] = …`, an array of packed `m[1][1][2:1]`)
  selects whole sub-elements (4 bits, `1011`) as other simulators do; vita read two flat bits. An
  out-of-range, reversed or variable-offset inner select is a loud error.
- **Constant expressions in a self-determined position fold at their own width** (IEEE §11.6.1):
  with `localparam logic [3:0] C = 15, D = 1;` a typedef cast bound `logic [C+D:0]`, a generate index
  `g[C+D]`, a declared range (`logic [C+D:0] v`, a `localparam` range, an unpacked dimension, a
  function local), an `int` / `logic [N:0]` constant's own value (`int E = C + D` is 16, `logic [3:0]
  F = C + D` is 0) and `-C+16`, `(C+D)%3` inside them now match both oracles (the cast was 17 bits,
  `$bits` of the range 17, the index out of range). An untyped `localparam G = C + D` and an enum
  label keep the earlier reading (the two oracles disagree there).
- `break` inside a labelled loop (`L: for (…) … break;`) parses. Known, unchanged: a typed
  parameter's initializer still folds `/ % >> >>>` unbounded and wraps after (`localparam logic [7:0]
  M = (P + 8'd100) % 8'd7` with `P = 200` is 6, other simulators 2) — ROADMAP §2 row 14.

- **An unsized fill inside a sized parameter initializer** (`localparam logic [39:0] X = '1 ^
  1'b0;`, `'0 - 1'b1`, `('1 > 8'd200)`, `'1 * 1'b1`, `~('1 ^ 1'b0)`, …) is sized by the declared
  width in both constant lanes (33–64 bits and wider), as in both oracles; a fill beside a
  comparison operand takes that operand's width, a fill as a logical operand / ternary condition
  / `**` exponent is one bit. Package parameters included. Unchanged: an instance-override
  expression containing a fill (`#(.P('1 ^ 1'b0))`, an axis the oracles split on).

- **A packed-struct member width now folds at the expression's own width** (IEEE §11.6): a 32-bit
  `int unsigned W = 4294967295` under `logic [$clog2(W+2):0]` and two 4-bit constants under
  `logic [C+D:0]` wrap as they do in iverilog and verilator (were 35 and 17 bits, silently).

- **`define default argument values** (IEEE 1800-2017 §22.5.1): `` `define M(a, b = 5) `` — an
  omitted trailing actual (`` `M(1) ``) and an empty one (`` `M(1,) ``) take the default, which may
  be a literal, an expression, a parenthesised text, a string, a replication, an empty text or
  another macro (bound at use time, so a macro defined after the `define but before the use
  resolves). An omitted actual whose formal has no default is the arity error it was.
- **Directives and comments inside a macro body**: a body written one directive per continued
  line (`` `ifdef X \ `` … `` `else \ `` … `` `endif ``) expands with each directive on its own
  line and is evaluated at expansion time; a `// comment \` line continues the definition and the
  comment is dropped (ibex's `prim_assert` macros). A blank actual whose only content is a comment
  (`` `ASSERT(x, y, /*clk*/, /*rst*/) ``) takes the default.
- **`` `__FILE__ `` / `` `__LINE__ ``** (§22.13): the use's file name as a string literal and its
  line — inside a macro body the line where the use's argument list closes, through an `include the
  including use's own file and line.

- **A select, struct member or bit of an array-parameter ELEMENT folds in every constant
  position.** `localparam int X = P[1].b;`, `logic [A[1][3:0]-1:0] v;`, `if (S[1].b == 2)` in a
  generate, `c #(.R(A[i][7-:4]))` as a child override (ibex_cs_registers' PMP reset table),
  `{A[1][3:0]{4'hA}}`, `{A[0], A[1]}`, `$bits(A[1][4:0])`, `A[1][7] ? … : …` — for a body,
  generate, header (overridden) or package array (`p::A[1]`, `import p::*`), with the element's
  declared direction, LSB and sign. iverilog rejects every unpacked array parameter; verilator is
  the oracle.
- **The `$size` family in a constant context** — `$size` / `$left` / `$right` / `$low` / `$high` /
  `$increment` / `$dimensions` / `$unpacked_dimensions` — over an array parameter (module,
  package, `p::A`, header, a generate loop bound) and over a parameter with a declared range; on a
  multi-packed parameter (`logic [3:0][4:0] P`) the parser answers from the dimensions it
  flattened, at runtime too.
- **`pkg::X` and an array element inside an untyped constant concatenation** (`localparam L =
  {1'b1, p::X}` was loud where the typed twin folded).
- **A vector typedef whose range names a package constant casts** (`typedef logic [CBOUND_W-1:0]
  cbound_t; cbound_t'(addr >> exp)`, ibex_cheriot_pkg).

### Fixed

- **An untyped parameter initialised by a select was 32 bits wide at exit 0** — `localparam L =
  W[3:0]; $bits(L)` printed 32 (both oracles 4), `localparam L = A[1]` over 8-bit elements 32
  (oracles 8); a select is self-determined (§11.5.1) and an element read has the element's type.
- **`$size(P)` on a multi-packed parameter would have read the flattened range** (8 for
  `logic [1:0][3:0] P`, both oracles 2) — answered by the parser from the recorded dimensions.
- **A generate-scope scalar named like an outer constant array now shadows it in every constant
  consumer** (`localparam int ROT[0:3] = …; generate if (1) begin : g localparam int ROT = 99;
  logic [ROT[1]:0] v;` declared 21 bits reading the outer element; verilator 2).

- **A header `import` is visible to the header's own parameter defaults and ranges.** `module m
  import p::*; #(parameter perm_t X = Dflt, parameter logic [W-1:0] Y = Mask)` — and `import p::X`,
  a comma list, two packages, a compilation-unit import — binds `Dflt`/`W`/`Mask` (a constant, an
  enum label, `$clog2(N)`, `$bits(t)`, an expression of them) for every header shape: a typed /
  untyped / ranged parameter, a header `localparam`, a sibling, a port width, an instance override
  of such a parameter, a child override naming it; the interface twin (`interface i import p::*;
  #(parameter int N = W)`) likewise, and an interface body `import` binds its constants. Every ibex
  module header (`ibex_top`, `ibex_core`, `ibex_lockstep`, `ibex_if_stage`) is this shape. A header
  default naming a constant that a BODY import brings in stays loud (IEEE §26.3; the oracles split).
- **A scoped typedef whose dims name the package's own constants** works without importing them:
  `package p; parameter int W = 4; typedef logic [W-1:0] t; endpackage … p::t v;` (`$bits`, packed
  multi-dim dims, a header `parameter p::t X` — the dims are re-spelled `p::W` at `endpackage`).

### Fixed

- **A parameter's declared range that does not fold is loud** — `parameter logic [Nope-1:0] X =
  4'h9` (header, body, generate scope, package scope) reported `$bits(X)` = 32 at exit 0 where
  both oracles refuse the design; it is now the same E3009 a net's range gives. A bound vita merely
  cannot fold yet (a constant function call) is unchanged.
- **An explicit import colliding with a local declaration is loud** (`import p::W; … localparam W
  = 9;`, or a header parameter / port / variable / type of that name — IEEE §26.3, iverilog
  rejects it): a constant of that name silently answered the package's value.
- **Inside a package, the package's own declarations shadow a wildcard import** (`parameter int K
  = 9; import q::*;` read q's `K`), and an explicit import of a name the package declares is loud.
- **A package typedef whose dim names a constant the package itself imported** (`package p; import
  q::*; typedef logic [QW-1:0] t;`) is laid out with q's value everywhere `p::t` is used; it used
  to bind whatever `QW` meant in the USING scope.
- A compilation-unit `import p::X;` is shadowed by a module-local declaration of `X` in silence
  (an outer scope); only a same-scope collision is the §26.3 error.

- **Nested packed structs and constant-width struct members.** A `typedef struct packed` member may
  be another packed struct/union typedef (`perms_t perms;`, ibex_cheriot_pkg's `cap_t` /
  `decoded_cap_t` / `bound_result_t`): any chain `s.a.b.c` / `arr[i].a.b` reads, writes,
  sub-selects (`s.perms[3:0]`, `s.perms.q[1]`), `$bits`, ports, function locals, `always_comb`,
  compare/concat, a `'{…}` whose element for a nested member is itself a `'{…}` (positional or keyed,
  recursed per member) or a plain value, `s.perms = '{…}`, a `default:` fill, a decl-init, a
  `localparam` / package `parameter` of the type, and a struct-typed cast `cap_t'(e)` (also in a
  constant — `parameter cap_t ROOT_CAP_TX = cap_t'(ROOT_DECODED_CAP_TX)`). A member's width may
  name a constant — `logic [W-1:0]`, `[0:W-1]`, `[W+3:4]`, a typedef of one, `$clog2(N)`, `W/2`,
  `p::W` — where `W` is a `localparam`, a package `parameter`, or a body `parameter` of a module
  with an ANSI parameter header (IEEE §6.20.1), reached directly or through `import p::*` /
  `import p::W`; an overridable `parameter` (a header parameter, a body parameter without a header)
  stays loud, and a port / variable / generate-local `localparam` of the same name shadows the
  constant. A fill (`'0`/`'1`/`'x`/`'z`) inside a struct `'{…}` now folds in a constant
  (`parameter cap_t NULL_CAP = '{default: '0}` was loud). Verified against iverilog 13.0 and
  verilator 5.050 (102-cell census, 65 loud→correct, 0 silent); `ibex_cheriot_pkg.sv` elaborates
  with 0 errors (was 50). Still loud: a `default:` value for a nested member that is neither a fill
  nor 0, an enum method through a chain (`o.i.e.name()`), a packed array of a struct typedef as a
  member (`in_t [1:0] i`), a packed struct inside an unpacked record, `$bits(pkg::T)`, a
  hierarchical read through a member, an indexed member write, and a member width from `1 << 3`,
  a sized literal, a narrow-typed localparam or a forward reference.
- **An array parameter in the ANSI `#(…)` header.** `module ibex_top #(parameter ibex_pkg::pmp_cfg_t
  PMPRstCfg[PMP_MAX_REGIONS] = ibex_pkg::PmpCfgRst, parameter logic [PMP_ADDR_MSB:0]
  PMPRstAddr[PMP_MAX_REGIONS] = ibex_pkg::PmpAddrRst, …)`: a whole-array default (`= pkg::Rst`, an
  imported bare name, a sibling header array — and a body `localparam L[2] = p::R`, loud before)
  and the instance override channel for aggregates — a `'{…}` of constants, `pkg::Arr`, the
  parent's own array parameter forwarded (`.PMPRstCfg(PMPRstCfg)`), a pattern of the parent's
  elements, named or positional, instance arrays. Element types: vectors, `int`/signed atoms,
  struct/enum typedefs (scoped or imported). Verified against verilator 5.050 (183-cell census,
  109 loud→correct, 0 silent). Still loud: a nested (2-D) override pattern, an override or
  whole-array default of elements wider than 64 bits, `defparam` onto an array parameter, an
  interface-header array parameter, `$size(A)` in a constant, a select of an element as a child
  override (`A[i][MSB-:W]`). Newly loud (was a silent leniency): an array parameter whose
  whole-array default names a VARIABLE array.
- **A parameter with more than one packed dimension.** `parameter lfsr_perm_t RndCnstLfsrPerm =
  {160'h…}` over `typedef logic [W-1:0][$clog2(W)-1:0] lfsr_perm_t` (ibex), and the keyword spelling
  `parameter logic [Dw-1:0][Iw-1:0] StatePerm` (prim_lfsr's header, dims naming the instance's own
  overridable parameters) — body `localparam`/`parameter`, ANSI header with default and instance
  override, package (wildcard / explicit / scoped `p::P[i]` reads). The parameter is declared flat
  and `P[i]`, `P[i][j]`, `P[i][a:b]`, `P[i][o+:w]`, `P[a:b]` are rewritten to the flat part-select;
  `$bits`, whole-value reads and constant contexts see the packed bits. Verified against verilator
  5.050 (195-cell census, 141 loud→correct, 0 silent). Still loud: `$size`/`$left`/`$dimensions` on
  it, a `'{…}` value, an array parameter of such a type.
- **A block-local plain declaration that shadows a struct/enum/packed-md-bound name shadows it
  for the block only** (the outer binding returns after `end`; before, the outer read was silently
  wrong for a packed-md parameter and loud for a struct variable).
- **An array parameter of a struct or enum typedef.** `localparam pmp_cfg_t PmpCfgRst[16] =
  '{ '{lock: 1'b0, mode: PMP_MODE_OFF, exec: 1'b0, write: 1'b0, read: 1'b0}, … };` (the ibex PMP
  reset table) — positional or named element patterns, `'{default: v}` inside an element, an
  outer `'{default: '{…}}`, a packed literal or a struct-typed constant as an element, `[N]` /
  `[N-1:0]` / `[0:N-1]` dimensions, a comma list, a generate block, and a package (`parameter` or
  `localparam`, read through `import p::*`, `import p::X` or `p::X[i]`). Elements read whole,
  by member (`P[i].mode`, constant or runtime index), in `$size`/`$bits`, `foreach`, `case`
  items, as a function actual and as an instance override value. The same per-element desugar
  now applies to a struct-array VARIABLE's `= '{ '{…}, … }` declaration initializer and to a
  whole-array `V = '{ '{…}, … }` assignment, both previously rejected. A `parameter` array
  inside a PACKAGE is accepted (IEEE §6.20.1: it is a `localparam` there); a module-body
  `parameter` array, an ANSI-header array parameter, a multi-dimensional struct array parameter
  and a member/select of an element inside a CONSTANT expression stay loud.
- **A parameter or localparam may be typed by a user `typedef`.** `localparam exc_cause_t
  E = '{irq_ext: 1'b1, irq_int: 1'b0, lower_cause: 5'd3};`, `parameter lfsr_seed_t S =
  32'hac53_3bf4;`, `localparam p::u Q = 6'd9;` — in a module body, a package, a generate
  block, an ANSI `#(…)` header and a comma list — where before every one was an E2002 at
  the parameter name (the first 50 diagnostics of ibex). A struct-typed parameter takes a
  positional or named `'{…}` pattern and its members read as constants
  (`E.lower_cause`); an enum-typed one carries the label and its methods (`E.name()`);
  the bindings follow `import pkg::*` / `import pkg::X` into the importing module, for
  package variables too. Kept loud in v1: a multi-dimensional packed typedef
  (`logic [N-1:0][M-1:0]`), an array parameter of a struct/enum typedef, an unpacked
  struct, and a `'{…}` as an instance override value.

### Fixed

- **A package's derived constant reads its sibling at the declared width.** `package p;
  localparam logic [3:0] P = 5'h1F; localparam W = P + 1;` folded `W` to 32 (both oracles
  16) — the package fold bound the untruncated value; a module reading `P` already saw 15.
- **A module-local declaration shadows a wildcard import (IEEE §26.3).** `import p::*;
  logic [5:0] P = 42;` read the package's `P` (both oracles 42) for a variable, a header
  parameter, a package variable and a wide constant alike; an explicit `import r::P` after
  `import q::*` is r's in layout as well as value; a generate block scopes its own
  struct/enum bindings.
- **An `import` inside a generate block is a loud error** instead of being silently
  ignored (it read the module-scope binding where both oracles apply the block's import),
  unless the module already imports the same package or symbol; an `import` written
  directly in a bare `generate … endgenerate` region is applied at module scope (§27.3).

- **An unsized fill (`'0`/`'1`) in a constant expression is sized by its context.**
  The integer constant lane read every fill at a hard 32 bits: `localparam U = '1 ^
  1'b0;` was 4294967295 with `$bits(U)` 33 (both oracles 1 and 1), `$clog2('1)` was
  32 (0), `$bits('1)` was 32 (1), `-G U='1` on an untyped parameter bound −1 at 32
  bits (verilator: 1 at 1 bit), a right shift by `'1` shifted everything out, and
  `generate if ('1 == 1'b1)` took the else branch. A fill now has no width of its own
  in the width-aware walk and folds at the region's width — one bit when nothing is
  beside it, the sibling's width otherwise (`4'd8 - '1` is 9) — an untyped parameter
  whose initializer holds a fill takes that value and width, and a fill override of an
  untyped parameter is one unsigned bit. 21 of a 93-cell census move, none regress,
  the examples' output is byte-identical. A fill as the left operand under a TYPED
  declaration (`logic [7:0] A = '1 >> 2`) is the separate, recorded ROADMAP §2 row 30.

- **A read of a whole-net copy after the same process wrote its source sees the
  new value.** `wire [7:0] c; assign c = v;` and then `v = 8'hA5; cap = c;` in one
  `initial`/`always` body latched `cap = 00` — the copy is driven by the continuous-
  assign settle, which runs between process batches — where iverilog and verilator
  both latch `a5` (iverilog collapses such a copy into its source). Every width and
  net kind, chains, the `wire c = v;` form, a port copy read from the parent, a read
  through a function, a write through a task: 59 of a 91-cell census move, none
  regress, and the examples' VCDs are byte-identical. Reads in ANOTHER process in the
  same delta are a race the LRM leaves open and keep the settle's value; a forced copy,
  a copy whose declared sign differs from its source's, and a 2-state copy are excluded. A store-side forward that would
  also cover the race was built, measured against picorv32 and a UDP chain, and
  rejected (ROADMAP §2 row 33).

- **A reduction operator inside a declaration bound sizes the declaration.** The six
  IEEE §11.4.14 operators (`& ~& | ~| ^ ~^`) folded only where a declared width reached
  them; every other constant position — a packed range, an unpacked dimension, a port
  range, an untyped parameter's initializer — got no value, and the bound consumers
  read "no value" as one bit at exit 0. `wire [((|4'b1010)+1):0] x;` was 1 bit where
  iverilog and verilator declare 3, `input [((|P)+7):0] p` truncated its actual across
  the module boundary, and `localparam R = |4'b1010;` was refused. All of these fold
  now — in a range, a dimension, a port, a replication count, an indexed part-select
  width, a generate condition, a constant function's formal (196 silent and 64 loud
  cells of a 422-cell census, none regressed) — an untyped parameter initialised by a
  reduction or a `!` has that operator's type (`$bits(R)` is 1), and a reduction whose
  operand width the constant domain cannot read refuses with a message naming why.
  Residue, tracked in ROADMAP §2: a reduction over an operand with x/z bits still
  declines, and one over a parameter declared ascending (`[0:3]`) or with a non-zero
  low bound (`[7:4]`) refuses where it used to be a silent one bit.

- **A shift amount written as an unsized fill is one bit, not 32.** IEEE §11.4.10 makes
  a shift amount self-determined and §5.7.1 gives an unsized fill in a self-determined
  position a width of one, so `'1` shifts by 1. The wide constant folder sized it at a
  hard 32 instead, got `0xFFFFFFFF`, and saturated every such shift to zero:
  `localparam logic [39:0] R = 40'hFF << '1;` was `0000000000` where iverilog and
  verilator both give `00000001fe`. 288 of an 880-cell census move, none regress, and
  `'0` — a shift by zero at any width — is unchanged. An `'x`/`'z` amount still refuses.
  A right shift by a fill is still answered by the other constant lane and stays wrong;
  that lane's own hard-coded 32 is tracked as one class in ROADMAP §2.

- **A size cast now evaluates its operand at the LRM width, and sees constant leaves.**
  `N'(expr)` over a context-determined operation (`+ - * / % ** << >> >>> & | ^ ~ ?:`)
  only took the context path when every leaf was a net; a parameter, localparam,
  genvar, enum label, package constant or >64-bit parameter anywhere in the operand
  dropped the whole cast to a self-width evaluation, so `64'(~(W32 + 32'd1))` with a
  32-bit parameter zero-filled the top half and `8'(-EA)` on a 4-bit enum label
  computed at 4 bits. The operand is also evaluated at `max(N, its own self width)`
  rather than at N, which fixed `8'(13 + (s8 >> 2))` (the 32-bit literal makes the
  shift run at 32 bits) for net leaves too. Inline function/task formals that shadow a
  module constant, and generate-scope localparams that shadow a module net, are
  resolved in the lowering's own order. Operands the elaborator cannot yet give a
  width to — a hierarchical or class-member read, a hierarchical call, an inline
  formal bound to one, an override-typed parameter (see the known limitation on
  untyped parameter overrides) — keep the behaviour they had.
- **A continuous assign that calls a function no longer re-runs it on every scheduler pass.**
  `assign y = f(...)` was re-evaluated on every settle pass of every delta of every cycle,
  because the check that decides which assigns may be skipped answered "not skippable" for any
  call. `verilog-ethernet` pays for that eighty times over — `lfsr.v` generates one
  `wire [39:0] mask = lfsr_mask(n);` per LFSR bit with `n` a genvar, so eighty
  constant-argument calls ran forever. Measured over a 20-cycle run: **99.99% of the runtime**
  in those two source lines. The pinned benchmark run went from an extrapolated **~38 hours to
  2.2 seconds**, against iverilog's 7.7 s, with the same digest.
  ⭐ The rule that makes this safe is not "the function is pure": it is that the dependency set
  is COMPLETE. Both reference simulators re-evaluate a continuous assign exactly when a net in
  its sensitivity list moves, so vita now collects the module nets a callee reads — through
  nested calls too — and matches that rule. A function that reads a net through no argument
  keeps tracking it; a function that carries a static local between calls keeps working,
  because iverilog carries the same state under the same trigger rule.
  ⭐ Two long-standing wrong answers went with it: a `$display` inside such a function with no
  dependency printed **30 times** over a five-cycle run and now prints **once**, which is what
  both oracles print; an `$error` likewise went 30 → 1. Give the same function a dependency and
  the count becomes one per change of it (26 → 3 on one probe) — the same rule, a different
  number, and one no oracle can arbitrate: iverilog's sensitivity list for such an assign is
  empty and verilator aborts on the first `$error`.
  ⚠️ A system FUNCTION in the body still declines, so `assign m = f()` where `f` reads
  `$random` or `$time` keeps re-drawing while both oracles freeze it. Closing that means naming
  what `$random` advances, and a seed is not a net.
  ⚠️⚠️ And a function that keeps a COUNTER in a static local is not certified — its value is a
  function of how many times it has run, which is the one thing this change alters. Two rounds
  of adversarial review found four ways in: a live dependency; a `release` on the driven net
  (which re-evaluates the driver deliberately, so a released wire snaps back in the same
  settle); a zero-parameter function keeping the counter in its return variable; and a counter
  laundered through a packed part-select, which was wrongly read as writing the whole net. Adversarial review built that design and measured the first
  version answering `2 3 3` where the previous release answered `3 3 3` (verilator's answer
  exactly) and iverilog says `1 2 3`. Such an assign now keeps the previous behaviour. With no
  dependency it is certified and evaluated once, which is what both simulators do — and on the
  same counter function that turns a `did not converge` failure into iverilog's answer.

- **`$finish` and `$stop` inside a function or task body no longer refuse the whole design.**
  One statement in a library function refused all 2,155 lines of `verilog-ethernet`:
  `lfsr_mask` guards its `$finish` with a parameter comparison every instantiation in the tree
  satisfies, so it never executes — and the check is a static walk, which sees it anyway. The
  shape is now accepted, and a `$finish` that is actually REACHED ends the run with a located
  fatal (`F-RUN-FATAL`, naming the file, line and instance path) rather than being performed.
  ⚠️ Refused rather than performed on purpose: a function body that stops half-way still owes
  its caller a return value, and iverilog, verilator and vita each pick a different one, so
  choosing any of them would trade a loud refusal for a silently wrong number. A `$finish` in a
  TASK is unaffected and still ends the run cleanly, and so is one in a function with an
  `output` formal, which is routed differently.
  ⚠️ The rest of the body still executes after the fatal is reported — the boundary is the
  enclosing statement, exactly as it is after a `$fatal`.
  ⭐ Together with the change above this takes the workload corpus to **10 of 10** — every
  third-party design vita has been measured against now runs, at a geometric mean of **1.93×
  iverilog's speed** across the seven third-party workloads that carry a timing.

- **A constant wider than 64 bits is computed in the width the declaration states.** The wide
  constant fold evaluated every node at the expression's own width and resized afterwards, which
  §11.6.1 says is not the same operation: a context-determined operator takes its width from the
  surrounding assignment, and resizing later cannot put back what was never computed.
  `localparam logic [127:0] C = ~32'd0;` was `0000000000000000ffffffffffffffff` at exit 0 where both
  oracles give 128 ones, and `3 ** 41` at 128 bits was refused outright. Over two censuses of 312
  cells: 159 fixed, none regressed.
  ⭐⭐ Four separate pinned tests turned from a refusal into a correct answer, and each had named this
  exact prerequisite in its own docstring — *"until the walk can carry a context width"*, *"the wide
  fold cannot widen a context"*, *"this walk cannot carry a context width, so it declines"*. One test
  file no longer has a way to assert a refusal at all.
  ⚠️ Three defects in the first version, all found by adversarial review and two of them by both
  lenses independently: a leading parenthesis routed past the whole change and installed a *narrower*
  answer than before; operands were extended in their own signedness where §11.8.2 decides the
  expression's sign first (vita's own runtime already did this correctly, so the constant domain was
  contradicting it); and widening a value containing x or z replicated the unknown bit, turning a
  refusal into a silently unknown result.
  ⚠️ The parameter-override channel is deliberately unchanged: most of its cells are a recorded
  oracle split where verilator agrees with vita, and "fixing" them would pick a side.

- **A shift's count is now read as unsigned, which is what the language says and what every
  other lane in vita already did.** IEEE 1800 §11.4.10 makes a shift's right operand
  self-determined *and* "always treated as an unsigned number". The constant domain gave it the
  operand's own signedness — correct for a ternary condition and a select index, wrong here — so a
  narrow signed count arrived negative and every shift by it collapsed to 0.
  ⭐⭐ It needed no function and no name to reach, which is not how the gap was filed:
  `logic [(16'h0100 >> 3'sb101)-1:0] bus;` declared a 2-bit bus where both oracles say 8, and
  `generate if (16'hFF01 << 3'sb101)` took the **wrong branch and deleted its body**, both at exit
  0. Also an unpacked dimension, a `repeat` count, a `-:` width and a parameter bound.
  ⭐ Every affected cell was vita contradicting itself before any oracle was asked: the runtime
  lane and the >64-bit constant lane were already right, and the >64-bit lane is where the correct
  implementation had been sitting all along, citing this clause. Over the review's sweep, vita's
  const-vs-runtime contradictions went from 346 to 36.
  All three constant folds call one helper — review found the third would otherwise have been left
  out, which is this project's recurring defect in miniature.
  ⚠️ The count's width has to be a *fact*, and that limits the fix: it is applied to a literal, an
  operator tree over literals, and a name whose width is a declared local. A module-scope name
  keeps the old answer, because its width comes from a map that records an untyped parameter's
  *default* rather than the type its override gives it — reading the count signed had been
  accidentally immune to that, and reading it unsigned turned it into 21 wrong values. Widening it
  needs provenance work that is already blocked elsewhere.

### Investigated — built, measured, reverted

- **A module-scope parameter's declared width is still not a fact the constant fold uses — built,
  measured and reverted.** `localparam logic signed [7:0] NM = -8'sd2; localparam logic [63:0] X = NM
  ^ 64'h0;` is `fffffffffffffffe` in vita where iverilog and verilator both give
  `00000000000000fe`, and vita contradicts itself: the same expression over a function LOCAL folds
  `00…fe`, because a local's declared width lives in the interpreter's environment and the
  module-scope initializer folds through a width-unlimited walk that has no context to convert a leaf
  into.
  Routing that initializer through the width-aware entry the constant-function interpreter already
  uses does fix it — a 44-cell census went from 27 divergent cells to 3, a four-operator residue
  closed, and a pinned `>>>` self-contradiction went away. It was reverted anyway, after three review
  rounds and seven blocking defects. Five were in the gate and were fixed; the last two are in the
  shared width-aware walk itself and were there from the start. The sharper one is that a shift's
  right operand is self-determined and unsigned, and the walk pushes the assignment context onto it,
  so a narrow signed count sign-extends and `16'hFF01 << 3'b101` becomes 0 — which is **reachable
  today through a constant function**, with no routing involved. That has to be fixed first, in a walk
  shared with the constant-function interpreter, and it is a different blast radius.
  What ships is the record: the diagnosis, both prerequisites, and a pinned test naming what a fix
  must move and what it must not.

### Fixed

- **A module-scope enum label is now visible to everything declared under it, and the read-only
  rule for a clocking input is asked in one place.** Two queue rows, and in both of them what the
  adversarial review measured mattered more than what the row said.

  - **An enum label binds in DECLARATION ORDER.** Labels used to bind after the whole body-parameter
    walk, so a `localparam` written below a `typedef enum` could not name one:
    `typedef enum logic [31:0] {EA = 32'hAB34} e_t; localparam logic [31:0] Q = EA;` was
    *"undefined name `EA`"* where both oracles print 43828 — while the identical text inside a
    PACKAGE folded, because a package binds its labels before any module body binds. One rule, two
    answers, decided by which file the enum lives in.
    ⭐ The row recorded only that spelling; it is broader. A param→label→param chain
    (`localparam A = 3; typedef enum {L = A + 1} e_t; localparam B = L + 1;`) is `A=3 L=4 B=5` in
    both oracles and was loud on `B`, and a label was equally invisible to a later declaration
    width, a later `generate if`, and a later typedef's label.
    The binding is now a quiet pre-pass inside the same declaration-order walk the body parameters
    already use. The pass after the walk STAYS, because a label whose value names a LATER parameter
    (`typedef enum {X = LP} e_t; localparam LP = 5;`) folds today and that shape is an oracle split —
    iverilog refuses to bind it, verilator folds it — so nothing on that axis moves.
    ⚠️⚠️ Binding twice is sound only if the two passes bind the SAME thing, and the first version
    shipped without checking. Two review lenses each measured the same two mechanisms independently,
    and a third only one of them saw; all three have one shape, a consumer that folds BETWEEN the
    passes keeping pass 1's answer while everything after keeps pass 2's — one label reading two
    values in one run at exit 0. Skipping an unfoldable label skipped the auto-increment counter
    with it, so `{A = LP, B}` bound `B` to 0 while `B` itself printed 6; an enum base whose width was
    not yet a fact skipped the mask, so `enum logic [W-1:0] {A = -8'sd2}` folded `fffe` where the
    second pass makes it 254; and a name in a label's value could resolve to a wildcard import in
    one pass and to a body `localparam` in the other. The first two are gated — the pre-pass declines
    the WHOLE typedef rather than one label — and the third cannot be seen by a gate, because the
    fold succeeds with a different answer, so the second pass now VERIFIES the first instead of
    silently overwriting it, and says so loudly when they differ.

  - **The clocking-input read-only rule is one funnel, and it covers nine tasks in two lowering
    positions.** §14.3 makes a clocking input read-only; vita enforced it from the LVALUE path only,
    so every other write position resolved the holding net through the ordinary READ path and wrote
    it at exit 0 while the real variable kept its contents. `deny_const_param_write` is now
    `deny_readonly_write`, asks the clocking question first, and is what all 21 write positions call;
    `$sformat`/`$swrite` did not go through it at all and now do.
    ⚠️ Review measured the census short by three: `$cast`'s destination — the guard the `$sformat`
    check cites as the model it *mirrors* — and the SEED of `$random` and `$dist_*`, which the engine
    advances, reached no funnel at all.
    ⚠️⚠️ And the first closure was defeated by one keyword. A destination inside an `automatic` task,
    or written hierarchically, is lowered before the name it points at exists, so the funnel was
    handed a poison net and answered nothing — `$readmem*` was loud there only because it happens to
    carry a side map for an unrelated reason. Those destinations are recorded at lowering time and
    the question is asked again once the net exists, so adding `automatic` to a design no longer
    turns the rule off.
    ⚠️ Both halves are hand-IEEE: iverilog 13 cannot parse a clocking block at all. verilator carries
    accept/reject, and rejects all fifteen spellings with *"Cannot write to input clockvar"*.

### Changed

- **`corpus-runner` can record a divergence the ORACLE cannot arbitrate.** `verilog-axi` elaborates
  and runs now, and its digest is not iverilog's — the whole difference is 29 x-cycles of a 123,166
  cycle run, on the time-zero continuous-assign event ordering that ROADMAP §2-N measured and ruled
  un-arbitrable (iverilog fires for `a | b` and not for `a & b`, with identical operands and
  identical values). Grading that as *"was loud, now silently wrong"* was true of the shape and false
  of this row, so the manifest gained an `Expect::Split` that pins BOTH answers: vita's own answer
  moving is still a regression, and the two agreeing again is reported as the promotion it would be.
  Corpus coverage reads 9/10.

- **The rest of the §2 queue, re-measured first — and the census closed three rows without
  writing any code.** Every remaining candidate was reproduced at HEAD against both oracles before
  anything was touched; that is what decided which four were worth taking and which were not.

  - **A `defparam` override now carries its expression's signedness.** Overriding a
    `parameter logic [127:0]`, the value has to be extended past the 64-bit lane and the integer
    alone cannot say how — `64'hFFFF_FFFF_FFFF_FFFF + 64'd0`, `-(64'sd1)` and `32'd0 - 32'd1` fold
    to the same number and do not all extend the same way. The `#()` channels record the
    expression's sign for exactly that reason; the `defparam` collector folded to an integer before
    the record existed, so `defparam u.K = -32'sd7;` came out
    `0000000000000000fffffffffffffff9` where both oracles give all ones.
    ⚠️ It records the sign only when the EXPRESSION carries it — a literal, or an operator tree
    over literals. Review measured why: the recorded signedness of a NAME is the sign of its
    declared initializer, and §6.20.2 lets a later override replace the type, so forwarding an
    untyped parameter (`defparam u.K = PW;`) would have sign-extended a value both oracles
    zero-extend. The `#()` spelling is wrong there too; unifying onto the wrong answer is not a fix,
    and that residue is recorded rather than shipped.

  - **A clocking INPUT is no longer writable through `$readmem*`.** §14.3 makes it read-only and
    vita enforced that from the LVALUE path, but a `$readmem*` memory argument is resolved through
    the ordinary READ path — so it wrote the clocking holding net at exit 0 while the real variable
    kept its contents. ⚠️ Two corrections from review, both measured: the guard has to ask from the
    PATH rather than the resolved net (a clocking input of an unpacked array has only a scalar
    holding net, which the array arm never produces), and it has to be scoped to argument 1 — the
    first version ran on every argument and refused `$readmemh(cb.fn, mem)`, where the clocking
    input is the FILE NAME and is only read. ⚠️ This closes the spelling the row was filed against,
    not the class: six more argument-writing tasks and the hierarchical spelling of `$readmem*`
    itself still reach the holding net, and that list is now written down.

  ⭐ **Three rows were closed or re-scoped by measurement alone.**
  - A queue line read *"`buf b(o, i)` is a pure bit move that the copy-net rule cannot see, because
    it lowers to `assign o = ~(~i)`"*. It is not a bit move: **that spelling IS the IEEE 1364 §7.3
    z→x coercion** a gate input performs. Measured on an undriven wire, `buf` gives `x` in vita and
    `z` in iverilog while the neighbouring `assign o = zin;` gives `z` in both — and iverilog's own
    `and` gate maps the same `z` to `x` one line away, so its buf answer is not a consistent reading
    of its own tables. Closed, with the ruling pinned.
  - The FST row said a dump with one time-table entry loses its values. The transcoder does emit the
    `$dumpvars` snapshot before any time step — but opening time 0 for it, built and measured,
    changes nothing: the values are absorbed into the writer's per-variable INITIAL value instead.
    The speculative change was reverted and the diagnosis rewritten.
  - Row 10 lost half its cells to an earlier slice: `pk::K[31:24]` and a `$bits`-sized net are both
    correct now, and only the bare-imported spelling is left.

  ⚠️ Four more rows were reproduced and left alone with the reason written down: two of them
  (`**` at a width wider than its operands, and an override whose top is context-determined) share
  ONE prerequisite with the row already marked do-not-start, so they are one infrastructure item and
  not three; the enum-label phase-order row has a concrete trap on both sides of the fix; and the
  t0 child-read row is a 2-oracle silent-wrong with zero corpus demand that would move
  `format_version` to 30.


- **Four §2 queue rows, and two of them were not what the queue said.** Each was re-measured
  against both oracles before any code moved, and the census changed the shape of two.

  - **A negative enum label on an UNSIGNED base kept its sign.** `typedef enum logic [7:0]
    { A = -8'sd2 }` printed `A` as **-2** where both oracles print **254**, made `A < 0` true,
    `A * 8'sd1` negative, and folded `localparam logic [15:0] LP = A` to `fffe` instead of `00fe`.
    The base is unsigned and the width is declared, so the sign is simply gone. §4.5.154 had OR-ed
    `v < 0` into the label's recorded signedness, on the grounds that such a base is illegal anyway
    and signed was the graceful reading; it is not the reading either oracle takes, and it made vita
    disagree with ITSELF — `%h`, a select, `$bits`, `-`, `+`, a concat, a `case` and the enum
    VARIABLE were all already unsigned. The label's value is now also stored canonical at its
    declared width, so the constant domain stops re-deriving a sign the label does not have.
    ⭐ A 64-cell census (8 declaration forms × 9 consumers, module and package scope) moved exactly
    the wrong cells; the `localparam` twin with the same base and value was correct throughout, and
    a signed base and a base-less `enum` keep their negative labels. Review measured three more
    fixes it did not claim: a net width `logic [A-1:0]` 4 → 254, `$size(arr[A:0])` 3 → 255, and a
    `generate if` that had been taking the wrong arm.

  - **A static function that assigned a module net dropped the write, silently.** The inline fold
    decided from the left-hand side's spelling alone whether a statement was the return value or a
    local, so `function f(); seq = seq + 7; f = 4'h3; endfunction` returned the right 3 with `seq`
    still 0 at exit 0 — where both oracles give 7. The `automatic` spelling of the same body was
    already honest (the frame path names it), so one rule had two answers depending on a keyword.
    The fold now carries the set of names the body OWNS — its formals, its locals, its own name —
    and refuses anything else with a message that says which name and why. ⚠️ That is a ladder move,
    not the destination: performing the write means emitting a statement from an expression-position
    fold. The cost is measured and accepted — a design whose foreign write is never observed was
    accidentally correct and is now loud.

  - **`$itor` of a REAL argument converted the IEEE-754 bit pattern.** `$itor(3.9)` was
    `4.615964438073390e18` where iverilog gives `4.0`: §20.5 defines `$itor` as integral→real, so
    the argument is rounded first (§6.24.1, half away from zero). ⚠️ Fixed on the VALUE in the one
    evaluator, not by inserting a cast at elaborate — review measured all three reasons the elaborate
    version was worse: an AST-level "is this real?" gate is blind to a real-returning FRAME function
    and to a hierarchical real net, a fixed-width integer intermediate FLIPS THE SIGN past 2^63
    (iverilog keeps `$itor(1e30)` as 1e30, so its model is not a round-trip through any integer
    width), and the inserted cast desugars into `$floor`/`$rtoi`/`$signed` nodes that `--obs-procs`
    then reported as builtin calls the source never wrote. `real'()` lowers to the same id and must
    not round; it never reaches the arm with a real argument, and all eight of its spellings are
    unmoved.

  - **§6.19's enum-label range check was fail-open on a parameterised base.** The parser folds base
    bounds with a literal-only fold, so `enum logic [W-1:0] { EA = 32'hAB34 }` with `-GW=8` ran at
    exit 0 where iverilog and verilator both reject the design. The check now has an elaborate twin,
    where the bound is folded. ⚠️ It reports only a value that fits under NEITHER the signed nor the
    unsigned reading, because the two folds disagree about what a based literal means (`8'shFF` is
    the pattern 255 to one and −1 to the other) — a legal `[W-1:0]` base with `A = 8'shFF` must not
    be rejected. An existing test asserted the old fail-open as a principle ("never over-reject on
    unknown width"); re-measured, both oracles reject that exact source, so the pin was holding a
    gap open and is re-aimed.

  ⚠️⚠️ **Adversarial review found five BLOCKING defects, all in the fixes, and every one is now
  closed.** They are worth listing because four of the five are the same kind of mistake — a rule
  written twice, or a predicate borrowed from a phase that does not share its inputs.
  (1) The new range check computed its bounds with `1i128 << w`, which WRAPS at 128 and overflows
  above it, so a legal 128-bit parameterised base was rejected and a debug build panicked from
  w=127 up; the check is now capped at the widths where it can fire at all, since a label value is
  an `i64` and cannot overflow a 64-bit-or-wider base.
  (2) Its "skip what the parser already policed" predicate was a hand-mirror of the parser's fold
  and drifted immediately, leaving `[(3):0]` and `[8'd7:0]` unchecked by BOTH — the exact hole the
  row exists to close. There is nothing to skip: a parser error halts the pipeline, so the mirror
  was deleted.
  (3) The three enum-label binders are documented as twins and were not — the package one took its
  auto-increment from the raw value instead of the masked one, so the same enum was correctly
  rejected at module scope and silently accepted in a package.
  (4) The mask turned a loud package-internal concat into a silent-wrong. The root was that a
  package makes its PARAMETERS' declared widths live for the rest of its own body and never did the
  same for its enum LABELS, so `localparam logic [15:0] WIDE = {A, B};` inside the package folded at
  the wrong width — `0003`, losing the high label. That is now fixed, which also repairs the
  positive-label spelling that was silently wrong before this slice.
  (5) The `$itor` gate, as described above.


- **A port connection invented a transition, and everything level-sensitive behind one woke
  on it.** `assign n = m;` between two whole nets of the same width — which is what a port
  connection lowers to, and `assign n[1] = a; assign n[0] = b;` is what a bus does — gives `n`
  no state of its own: it cannot hold a value its source never held. vita drove those nets from
  the time-zero structural settle, which runs BEFORE declaration initializers, so the settle read
  the source at its declared default and the run loop's first delta moved the net AGAIN once
  `reg m = 1'b0;` had landed. That second move is a real change, so it woke every `always @*`,
  `always @(n)` and `@(negedge n)` reading it.

  ⭐ Six lines, and the two rows have to disagree:

  ```verilog
  module sub (input wire p, output wire o);
    reg r; always @* r = p; assign o = r;
  endmodule
  reg  pr = 1'b0;              sub u1 (.p(pr), .o(o1));   // iverilog x, vita 0  ← the defect
  wire pw; assign pw = 1'b0;   sub u2 (.p(pw), .o(o2));   // iverilog 0, vita 0  ← must keep firing
  ```

  The second row is why "suppress the port bind's dirt" is the wrong fix: a constant driver really
  does move its net off `z` at time zero and both tools wake the waiter for it — the engine already
  carries the measurement that dropping that dirt broke 49 of 270 generated designs. The separating
  property is not *is it a port bind* but **did the source move**. It is also why the recorded
  proposal — seed the child port net from the source's declaration initializer — was too narrow
  twice over: the same defect appears with no port at all (`assign w = r;` inside one module), and
  an UNINITIALISED source must equally not manufacture an edge, which seeding cannot express.

  So vita now identifies the nets whose every continuous driver MOVES bits rather than computing
  them (whole net or a constant, in-range slice on both sides; equal widths; no delay; not a
  multi-driver resolution), redoes those copies after static initialization, and then suppresses
  the net's time-zero event unless one of its sources really moved. A driver that computes — an
  operator, a concatenation, a width change, a runtime index — is not a move: its output has an
  initial state and the settle's first evaluation is a real transition out of it.

  ⭐ **30 cells went from disagreeing with iverilog to agreeing, and none regressed** (117 cells,
  three ways): port binds of initialised and uninitialised variables, `assign w = reg`, alias
  chains, grandchild hierarchy, multi-bit ports, buses assembled one bit at a time,
  `assign w = v[0]`, single-driver `wand`/`wor`, and the `@*` / `@(p)` / `@(negedge p)` waiters
  behind all of them. Corpus digests, `.velab` bytes and the four examples' stdout and VCD are
  unchanged; `format_version` stays 29.

  ⚠️⚠️ **Two adversarial review rounds, one correction each, and they pull in opposite
  directions.** The first version handed a copy net its sources' event status verbatim
  (`dirty[n] := OR over its sources`), which reads as the same rule and is not: in vita `n` and its
  source are two nets with their OWN storage defaults — a driven `wire` starts `z`, a `logic`/`reg`
  starts `x` — where iverilog collapses them into one net with one default. So a source can
  legitimately move while the destination provably never does, and the OR arm woke a child module on
  a port that holds `x` for the whole run (16 of 56 generated cells). Round 2 then broke the
  correction: asking only the IMMEDIATE sources is wrong too, because a copy can stay put for a
  reason unrelated to its source — its own default already equals the copied value. With
  `assign vv = 2'b1z;` the vector moves, the `wire` copy of bit 0 does not (its `z` default already
  matches), and the `logic` copy of THAT does (its `x` default does not); iverilog fires on the last
  one and plain suppression did not. So the movement is carried along the chain, and the `x` twin of
  the same design — where iverilog is silent — is the control that keeps it from collapsing back
  into the OR arm. Both spellings are pinned.

  ⚠️ Three existing tests encoded the old behaviour and were re-measured rather than adjusted: two
  `bind` cells asserting verilator's extra time-zero line (iverilog, asked through the equivalent
  plain instantiation, prints only the later one), and a two-instance `case` cell whose scrutinees
  came from port-bound `reg`s with declaration initializers — both instances answer `x` in iverilog
  too, which also means that cell could no longer see the shared-capture bug it existed to pin, so
  its scrutinees are now written from an `initial` block, which IS an event.

  ⚠️ `verilog-axi` is still not promoted. Its register-slice shape is fixed — driving the unmodified
  `axi_register_wr` through a port-bound `reg` now matches iverilog cycle for cycle — but the
  crossbar reaches that slice through computed wires, and there iverilog is not self-consistent:
  with identical operands and identical values it reports a time-zero event for `assign w = a | b;`
  and none for `assign w = a & b;`. Matching that would mean reproducing an elaborator's folding
  table, not implementing a rule; ROADMAP §2-N records the measurement and the residuals.


- **`always @*` no longer runs at time zero.** IEEE 1800 §9.2.2.2 gives that implicit
  time-zero execution to `always_comb` and `always_latch`; a plain `always @*` waits for
  its inferred read set to change, exactly as `always @(a or b)` does. vita ran it, which
  turned an `x` into a definite value whenever nothing the block reads ever changes.

  ⭐ Three lines: `reg a = 1'b0; always @* star = a; always_comb comb = a;` gave
  `star=0 comb=0` where iverilog gives **`star=x comb=0`**.

  Found by censusing why `verilog-axi`'s digest differed from the oracle's — the crossbar's
  register slices compute their next-valid in an `always @*`, and vita's time-zero run made
  the whole write path definite where the oracle has `x` after reset. The fix is a one-word
  reclassification (`SensKind::Comb` → `Level` for `@*`): the scheduler already registers
  Level, Comb and Latch with the same level waiter over the same inferred read set, so the
  only thing that changes is the time-zero arm. No IR shape moves; `format_version` stays 29.

  ⚠️ Three things it uncovered, each fixed rather than papered over:
  - **A combinational UDP desugared to `always @*`** and so lost its output until an input
    first changed. A UDP is a primitive — it drives from time zero like a gate — so the
    desugar now emits `always_comb`.
  - **The native wake table armed a `Level` process with an EMPTY read set** where the
    engine arms none. Latent until now, because every previous `Level` came from an
    explicit `@(a or b)`, which always names nets.
  - Two test fixtures encoded the old behaviour. One is re-pinned; the other was asserting
    the tri-valued branch rule through a block that (correctly) no longer runs, and now
    asks its own question through `always_comb`.

  ⭐ picorv32 loses three spurious `W4029` warnings — reads of an unknown array index that
  only happened because a `@*` block ran at time zero. Its digest is unchanged.


- **A profile field said `attribution: "self"` and it was not self time (R7).** A reviewer
  measured a `builtins` row at **64% of a run whose real removal gain was 9.7%** — 6.6× over
  — and nearly published the 64%. Instrumentation overhead (~11%) does not explain it.

  ⭐ The cause is in the code's own comment, which was half of the story: what the timer
  subtracts is builtins nested inside a call, **not the ordinary expression work in that
  call's arguments**, which the arms evaluate inside the timed span. So
  `$signed(<big expression>)` charges the big expression to `$signed`. The label was
  accurate about nesting and misleading about everything else.

  `run.json` now says what the number is: `attribution` reads `"self-plus-arguments"`, a new
  `time_semantics` field states in one sentence that a row **ranks** and is an **upper bound
  on removal gain**, and — also asked for — `obs_overhead_est_s` reports what the timing
  itself cost, measured on the machine at emit time rather than assumed.

  ⚠️ Two pinned tests asserted `!contains("time_s")` on an untimed run and broke, because
  the new caveat names `time_s` in its prose. Both now ask for the `"time_s":` FIELD, which
  is what they meant.


- **A constant function could not write a part-select of its own return value, and an
  untyped parameter took the wrong width from a conditional.** Two gaps, one design:
  `verilog-axi`'s crossbar computes its base-address vector with
  `calcBaseAddrs[i*ADDR_WIDTH +: ADDR_WIDTH] = base` and then selects out of the result.

  ⭐ The census refuted the queue on both counts. It recorded "54 errors" and "a wide
  accumulator"; at HEAD there were **4 errors, all one expression**, and the return value
  is **exactly 64 bits** — no wide domain needed. Walking a ladder from a trivial constant
  function up to `calcBaseAddrs` put the first failure at a single line: the assignment arm
  accepted `Lvalue::Ident` and declined everything else, so even a CONSTANT-offset
  part-select had no fold.

  Shipped: a part-select write arm (read-modify-write on the integer environment) and an
  environment-aware select READ, so an index may mention a loop variable. The §11.5.1 span
  rule is now written **once** — `select_span`, called by both the expression form and the
  lvalue form, because `ast::Expr` and `ast::Lvalue` spell the same three selects in two
  enums and a read that disagreed with a write would be silent-wrong by construction.
  Threading the environment through is provably a no-op for every existing caller:
  `const_int_selfdet` is that evaluator with an empty environment, by its own definition.
  A `[msb:lsb]` lvalue stays loud — that pair is read in the base's declared DIRECTION and
  the constant-function width table records width and signedness but not direction.

  ⭐ The second gap is a **pre-existing silent-wrong** and reproduces with no function call
  anywhere: `localparam T = Z ? Z : 64'h0100000000000000` was **58 bits** (the value's
  magnitude) where §11.4.11 and both oracles say **64** (the wider arm). The rule was
  already in the tree — `const_self_width` has carried `max(then, else)` since the `**`
  exponent work — the untyped-parameter width inference simply never asked it, exactly as
  the concatenation arm beside it once did not.

  `verilog-axi` now elaborates and runs, completing on the **same cycle as iverilog**
  (123,166). ⚠️ Its digest still differs on a **third, independent axis**: the crossbar's
  registered valid outputs read `x` in iverilog and `0` in vita for the first cycles after
  reset (29 of 123,166 cycles). That is not this change's doing and is recorded rather than
  guessed at, so the workload stays un-promoted in the corpus.

  ⚠️ One regression, caught by a pinned test and not by reasoning: the new select arm
  initially RETURNED instead of falling back, which removed the module-scope answer for a
  nested select (`EA[15:0][7:0]`) and collapsed a 52-bit width bound to 1.


- **A package function containing a `case` stopped the whole design from elaborating (P0
  regression).** As soon as another function in the same package called it, every module
  that merely wrote `import p::*;` failed with E3009 — once per instance, 201 times on the
  reporting design — even though nothing instantiated or called either function. Introduced
  by the §12.5 scrutinee hoist for frame bodies; the module-scope twin of the same two
  functions always worked.

  ⭐ **The `case` was not the cause.** A package routine's body is reserved under TWO frame
  keys — its bare name and `pkg::name` — and the hoist recorded its capture net in a map
  keyed by SOURCE SPAN alone. The second reservation overwrote the first, so the first frame
  then lowered a write to a net living in the *other* frame's window, which the body
  validator correctly reported as "an assignment to a net outside the function". Both
  span-keyed maps (the `case` capture and its `repeat`-counter sibling — `repeat` reproduced
  the same failure) are now keyed on `(span, owning frame)`.

  ⚠️ A lookup from the wrong frame is now a MISS, which is the degradation the hoist already
  documented as safe (per-arm re-evaluation), rather than a foreign net. Class method bodies,
  which set the frame flag but reserve nothing, are explicitly given no owner so they miss
  too.

  The reported diagnostic complaint is answered a step further back than it was raised: the
  wording was accurate — vita really had generated a write to an outside net — so it is not
  reworded. What it could not say is *whose* net it was. A write to a **compiler-generated**
  (`$…`) net now says so and asks for a bug report, because no source change can avoid one.

  Values verified against iverilog through both maps and a nested package call.
  Corpus 10/10 byte-identical.


- **Nothing shipped for the `case` collective-signedness gap, and the reason is the
  finding.** §12.5 makes a `case` comparison unsigned as soon as one participant is, and
  that unsignedness must reach the scrutinee's own operators. vitamin applied the rule by
  wrapping the scrutinee in `$unsigned`, which stops at the wrapper — `$unsigned`'s
  argument is self-determined, and all four tools agree on that — so a `>>>`, `/` or `%`
  inside the scrutinee kept its signed reading and `case (b >>> 2)` took the wrong arm.

  ⭐ The fix was found and it needed no new machinery: re-lower the scrutinee through the
  sign-carrying context lowering §11.8.1 size casts already use, passing the scrutinee's
  own width so it borrows only the sign half. Six `case`/`casez`/`casex` cells matched both
  oracles, and `/` and `%` came along.

  ⚠️⚠️ **Reverted after four BLOCKING defects on one axis, every one created by the fix
  itself.** Replacing the wrapper instead of keeping it as the fallback dropped the rule
  entirely for scrutinees the new lowering cannot take. A signed function-call LABEL voted
  "unsigned". The predicate written to stop that voting drifted from the whitelist it was
  supposed to mirror — ⭐ the exact drift its own docstring warned about, and both review
  lenses found it independently. Fixing that surfaced a `$bits` label going from right to
  wrong, because `$bits` returns a signed `int` in SystemVerilog and vitamin folds it to an
  unsigned constant.

  ⭐⭐ The root is one sentence: the collective vote rests on `expr_self_signed`, whose
  "unsigned" is a DEFAULT rather than a fact for calls, non-whitelisted system functions,
  and constants folded from them. Making that vote load-bearing is the prerequisite, and it
  is not met. The prerequisite is now written into the queue with the measured cells, the
  fix shape, and the four defects, so the next attempt starts where this one stopped rather
  than rediscovering it.

- **`>>>` filled with the sign bit whenever its LEFT OPERAND was signed; IEEE 1800
  §11.4.10 says the fill follows the RESULT TYPE.** §11.8.1 makes that type unsigned as
  soon as ANY operand of the surrounding context-determined region is, so an unsigned
  comparand or addend next to the shift demotes it to a logical shift. A 303-cell census
  against both oracles put **70 cells** on the wrong side of it, with **zero oracle
  split** — the two tools never disagreed, so there was nothing to arbitrate:

  ```text
    reg signed [7:0] b = 8'shB3;   (b >>> 2) + 8'd0
      was 236          iverilog 44          verilator 44          exit 0
  ```

  ⭐ The unsignedness arrives from an operand the shift does not contain, which is why
  every part of the shift looks signed when you inspect it alone, and why the neighbouring
  spellings (the shift by itself, against a signed comparand, under `$signed`) are all
  correct. The arm read the left operand's own signedness under a comment asserting that an
  unsigned context *"MUST NOT demote a genuinely-signed `s >>> n`"*. Demoting it is exactly
  what the LRM requires.

  ⚠️⚠️ **And fixing it uncovered a second, larger rule.** Both frame call funnels evaluated
  an argument with the FORMAL's declared signedness as the context sign. §13.5.1 makes an
  argument bind an assignment, §11.8.3 lends it the formal's WIDTH — but §11.8.1 then says
  an expression's signedness does not depend on the left-hand side. Measured under
  iverilog, the formal's declared sign has **zero** effect: `fu16(8'shf7)` and
  `fs16(8'shf7)` are both `fff7`. That had been wrong from the start, but the old `>>>` arm
  ignored the context sign entirely, so shifts were accidentally immune; making the arm
  correct removed the cancellation and turned it into a wrong VALUE
  (`au(b >>> 2)`: 4294967276 → 44). The adversarial review graded that BLOCKING and it is
  fixed, which also closed a documented gap (`ff(8'shf7)` now reads `0000fff7` like
  iverilog rather than `000000f7`) and three pre-existing cells beside it.

  ⚠️⚠️ **THREE funnels, found one per review round.** After two were fixed, the soundness
  lens ran a twelve-site census and concluded "two needed the change and both got it" —
  and the DIFFERENTIAL lens found a third by measurement: a task called from inside another
  frame body, and only when the callee is non-suspendable, so one `$display` in the callee
  routes it to an already-fixed path. A census that enumerates sites can miss one selected
  by a property of the CALLEE; a sweep that varies the design finds it. That is the whole
  argument for requiring both lenses.

  Round 3 re-measured everything: **~9,200 cells, zero regressions, zero backend splits,
  the corpus byte-identical**, with the routing varied over automatic/static, task/function,
  `#delay`/`wait`/`fork`/`$display` bodies, nesting depth 1–4 mixing suspendable and
  non-suspendable callees, class and virtual methods, package and hierarchical calls, and
  every caller context.

  ⭐ A side ruling came out of it: for a signed DEFAULT argument, iverilog answers the same
  default two different ways depending only on whether the subroutine is a function or a
  task, while its own plain-assignment twin agrees with the task half. It is disqualified
  there by its own neighbouring answers; vitamin now matches verilator and is internally
  uniform where it was not. Pinned as a ruling in `oracle_split_rulings.rs`.

- **The inline function fold re-ran a body-local's defining expression once per
  REFERENCE.** vita has two lowerings for a user function; the inline one substitutes a
  local's defining RHS at every place the local is named, and the arena keeps ONE node
  that the evaluator then walks once per reference. Same defect as a shared `case`
  scrutinee and an eager `&&` right operand: a DAG walked as a tree.

  ```text
    reg u; u = $random;  g = u ^ u;    vita 3533466533   iverilog 0   exit 0
           u = $urandom; g = u ^ u;    vita 2354591315   iverilog 0   exit 0
  ```

  ⭐ A function reaches the inline path when it is not `automatic`, its return type is
  4-state (`function [31:0]` — `function int` is framed by `ret_two_state`, whether or not
  `automatic` is written), its body is straight-line, and it has no unpacked formal. That
  is not obvious and cost three failed reproduction attempts.

  A body that assigns a local from a NON-REPEATABLE RHS and then names it twice or more
  is now routed to the FRAME path, which binds the RHS to a slot once. Frame ⊇ inline in
  capability since §4.5.198/199, so this is routing rather than new machinery, and the
  review measured **6 shapes moving loud → correct** as well — `assign y = f(xin)` with
  `$random` in the body was an `F4016` delta-limit **fatal** before. The strongest single
  measurement is that six consecutive `$random` draws interleaved with a testbench's own
  now reproduce iverilog's entire stream, which shows one draw per call in the right
  order rather than an XOR that happens to cancel.

  ⚠️ Adversarial review found **three BLOCKING defects in the first version**, all mine.
  ⓐ `if let Blocking { lhs, rhs, .. }` swallowed `delay`: `body_needs_frame` ignores an
  intra-assignment delay and `fold_straight_line` deliberately ACCEPTS one with a warning,
  but the frame path refuses it — so `u = #3 $signed(a); fn = u+u;` went from `r=42` (the
  oracle's answer) to E3009 exit 1. **correct → loud.** The guard has to be body-wide, not
  per-statement, because the delayed assignment need not be the non-repeatable one.
  ⓑ Repeatability was judged on surface syntax where it has to be judged AFTER
  substitution — `u = $random; v = u; g = v ^ v;` gives `v` the same impure node, and
  seven of a 26-cell census survived through `+`, `{}`, `&`, `[m:l]` and a bare copy.
  ⓒ `walk_expr_refs` had no `Cast` arm, so `int'(u) ^ int'(u)` counted zero references;
  both siblings in the same file already had it.

  ⚠️ Two shapes of the same defect are NOT closed: a side-effecting callee firing once
  per reference, and an out-of-range element read reporting once per reference. Both
  bodies read something non-local, and the routing is gated on `body_reads_only_locals`
  because a framed call contributes only its ARGUMENTS to an implicit `always_comb`
  sensitivity list — routing them would drop a read from that list, which is a different
  silent-wrong. The gate is shared with two other routing clauses, so widening it is not
  a local change. Recorded, with a test pinning today's behaviour so whoever lifts the
  gate sees it go red.

  ⚠️ **Performance is not the reason.** Inline is Θ(refs^depth) and frame is Θ(refs·depth)
  — measured, fitted base 1.99 / 2.98 / 3.95 for 2 / 3 / 4 references, 27–29 ns per node
  visit, with the arena growing strictly LINEARLY (+20 bytes per level) while the visit
  count explodes: 774 bytes of arena and 305,831 visits per call at 4 references and depth
  8. But a census of all 203 `function` blocks in the corpus found 27 on the inline path
  and **25 of them have no body local at all**, so the corpus win is zero.


- **A block-local with the same name as a module-scope net was the module net.** vita
  flattens procedural block-locals into the module namespace, and the guard that makes
  that safe — a width/signedness check, a definite-assignment check, and
  `elaborate_netvar_decl` itself — sat behind one early `return` taken whenever the
  name also existed at module scope. Its comment said the case was "handled by the
  struct/enum/typedef shadow-scoping". It was not. So a shadow created no declaration
  at all and every reference resolved to the shadowed net, at exit 0.

  ⭐ One token separates the two behaviours: rename the MODULE net and the identical
  design is loud. A 46-shape census found **22 silent-wrong cells**, unanimous against
  both oracles:

  ```text
    logic[15:0] over logic[7:0]    val=ef  bits=8    both oracles: beef / 16
    real over int                  3.000000          both: 2.500000
    int signed over int unsigned   4294967293        both: -3
    enum over logic[1:0]           x=1 name=RED      both: x=5 name=GRN
    int x[0:3] over logic[7:0]     arr 1 1           both: arr 5 9
    read before write              55 (leftover)     both: 0
    write inside the block         module x=99       both: module x untouched
  ```

  The last row escapes the module: the shadowed net is readable by a hierarchical
  reference from another module and visible in `$dumpvars`, so a block that only ever
  named its own local was rewriting its parent's state, and the waveform showed the
  parent's net changing with no var for the local at all.

  The fix reuses machinery already in the tree. The function/task path (`$func$`) and
  the generate path both give a local a distinct key and were already correct; a shadow
  now earns a `$blk$<span>` scope the same way `automatic` and dynamic-storage locals
  have since §4.5.249. The condition that disqualified it — `module_names.contains(name)`
  — is now what QUALIFIES it, on ONE declaring block, because a shadow has nothing to
  coalesce with. `walk_scopes_key` already treats `$blk$` as transparent, so every other
  name in the block still falls through to the enclosing module net.

  ⭐ The same move closes the reference from OUTSIDE the block. That gate exists because
  "vita keeps a body's block-locals in a FLAT per-body table, so a reference outside the
  declaring block would silently resolve to the block-local" — false for a name that is
  not in the flat table. It is keyed on `scoped_block_locals`, which covers module
  process bodies only, so a FRAME body keeps both its flat table and its diagnostic.

  Census after: **40 of 46 match an oracle, 0 silent-wrong, 5 loud** (all
  non-shadowing sibling coalesces plus a parser gap). Eight shapes moved loud → support
  as well: a shadowing `string`, a shadowed `wire` (which reported E3018 and blamed the
  user for a net assignment they had not written), a larger local array over a smaller
  module array (E4002 twice at runtime), an `automatic` colliding with a module net, and
  a dynamic array shadowing a dynamic net.

  ⚠️ **Ten existing tests asserted the refusal this removes**, six of them named
  `*_is_loud` / `*_stays_loud`. Every one was re-measured against both oracles before
  being rewritten: all ten designs now produce the oracles' answer, so each is a value
  assertion now, and the two that are still loud say which guard actually fires — one
  of them passes for an entirely different reason than it was written for. ⚠️ One of the
  ten was a cell written in this same change, one edit before the gate it pinned was
  removed; its docstring claimed the scoping "does not teach the OUTER reference to
  resolve", which was a guess about machinery that had needed no teaching.

  ⚠️ The dynamic-pair diagnostic also listed "AND the name does not also name a net in
  the enclosing scope" among the conditions for distinct storage. That clause is now
  false and has been dropped. Recorded, not fixed: vita spells the waveform scope
  `$blk$<span.lo>` where iverilog uses the block's label — a pre-existing convention,
  but this change makes it visible on far more designs.

- **`&&` and `||` evaluated their RIGHT operand even when the LEFT one had already
  decided the result.** IEEE 1800 §11.4.7 evaluates the right operand only when the left
  does not determine the answer. vita's generic evaluator was an ordinary eager tree
  walk — `let l = self.eval(lhs); let r = self.eval(rhs);` — so a guard idiom did not
  guard. The operator's own RESULT was right in all 47 census cells; the damage was
  entirely in state the skipped operand should never have touched:

  ```text
    0 && (c.bump()==1);   then c.cnt      vita 1              ivl 0  verilator 0
    1 || (c.bump()==1);   then c.cnt      vita 1              ivl 0  verilator 0
    0 && ($random != 0);  then $random    vita -1064739199    ivl 303379748
    0 && (mem4[9] != 0);                  vita E4002, exit 1  both exit 0
    0 && f(1)   where f $displays         vita prints         neither oracle does
  ```

  ⭐ The `$random` row is the sharpest: vita's CONTROL draw is byte-identical to
  iverilog's, since the two share an LCG stream — so vita's test draw was provably the
  SECOND draw of that same stream while iverilog's was still the first. A skipped
  operand had consumed a random number. And the fourth row means the canonical
  `if (i < 4 && mem[i])` bounds guard reported an out-of-range read and exited 1.

  The reference implementation was four lines above the defect: the `Ternary` arm
  reaches a branch through a closure, so a branch runs only where the closure is
  called. `&&`/`||` now do the same. ⚠️ The deciding question is the operand's TRUTH
  VALUE, not a bit — `4'b01x0 || f()` skips (a set bit determines it) while
  `4'b00x0 || f()` must not (`Tri::Unknown`), and both oracles agree on both — so the
  predicate is written over `Tri`. Skipping is sound because the table row is constant
  across the right argument there, and rather than restate that answer the deciding
  truth value is fed back in as the right argument, so the one `log_bin_tri` table
  still produces it.

  The two compiled lanes (`native/wprog.rs`, `native_eval/`) have no control flow and
  keep evaluating both operands. That is the same VALUE — the table is total — but not
  the same DIAGNOSTICS, so both now DECLINE an `&&`/`||` whose right operand compiled to
  an indexed element load, which is character-for-character the guard their `Ternary`
  arms already carried, asked of the compiled OPS rather than of the expression shape.
  Only the right operand is guarded; the left runs on every path.

  ⚠️ The 6,240-test suite passed unchanged both before and after. Nothing in it
  evaluated a side-effecting `&&` operand, which is why 16 new cells exist. Adversarial
  review found 0 BLOCKING across ~93,000 differential cells and a nine-item code-path
  census; three NITs were documentation the change had made false, including
  `log_bin_tri`'s own doc comment still asserting *"neither operator short-circuits
  here and neither does the generic evaluator"* — on the function this change had just
  pointed `wprog.rs`'s header at.

  ⚠️ Two measured limits, recorded rather than closed. A statement whose `&&` right
  operand is an unpacked-array read at a RUNTIME index now falls out of both compiled
  lanes and costs up to 4.8× — its neighbours are unaffected, values are correct, and
  corpus demand is zero, but `if (valid && ram[addr])` is not an exotic shape. The
  decline is also invisible in `run.json`: `codegen.able` counts PROCESS BODIES and this
  is EXPRESSION admission, so observability reports full coverage on a design that lost
  it. Separately, the elaborate-time constant folders still evaluate both operands, so
  `localparam OK = (DIV != 0) && (100/DIV > 3)` is still E3009 where both oracles fold
  it to 0 — pre-existing and always loud, but it means the file that cites §11.4.7 is
  now the one that does not implement it.

- **A `case` evaluated its expression once per ARM TESTED — and, with no arm to test, not
  at all.** IEEE §12.5 evaluates the case expression exactly once. `lower_case` built its
  cascade from one shared scrutinee node, which is right in the arena and wrong in the
  evaluator: a shared node is walked as a TREE, so the expression ran again for every
  comparison. Measured against BOTH oracles, vita was wrong in two directions at once:

  ```text
    case (f(n)) 0: 1: 2: 3: default:   n=3    vita E×4   iverilog E×1   verilator E×1
    casez / casex, one arm before the hit     vita E×2   iverilog E×1   verilator E×1
    0,1,2: / 3,4,5:  (multi-label arms)       vita E×6   iverilog E×1   verilator E×1
    case (f(n)) default:  (no Match arm)      vita E×0   iverilog E×1   verilator E×1
  ```

  ⭐ The last row is why this was not a repetition count: with no Match arm there is no
  comparison, so the scrutinee was never evaluated at all — a `$display` inside it did not
  print, and the `E4002` an out-of-range read owes did not fire. The scrutinee is now
  captured into a temp before the cascade, which makes the count exactly one in every row.

  A runtime range report from the scrutinee now anchors on the READ rather than on the
  `case` keyword, which is also more precise than before the change. The capture carries
  the scrutinee's signedness (an unsigned capture would silently take a different arm,
  since each `CaseEq` pair is sized from it), is 4-state (`casez`/`casex` match on its own
  x/z bits), and is taken after §12.5's common-maximum width pass. It reuses the
  `$ia_tmp$` sigil so the existing VCD/FST filter covers it — no synthetic net reaches a
  waveform.

  Frame bodies are covered too, by a different capture net. A frame body cannot write a
  module net — `frame_write_lvalue` is `&self` and reaches only the activation window — so
  its capture is one of the frame's own slots, reserved by a new `reserve_frame_case_tmps`
  pass before the window closes. That is the same span-keyed handoff `repeat` already uses
  for its per-activation counter, and for the same two reasons: a frame's locals are a
  contiguous net-id range that closes before lowering begins, and "the Nth case in each
  walk" is exactly the agreement that drifts silently. The reservation runs over the AST,
  where nothing has an IR width yet, so it reserves at a placeholder width and the lowering
  patches width and signedness — which cannot move the window, since that window is a range
  of net IDs. A lookup miss degrades to the pre-existing per-arm re-evaluation rather than
  to a shared module net.

  ⭐ **The frame half is where the cost was.** `bench/keccak`'s `keccak_f.sv` spends 63.8%
  of its run inside `run_frame_call`, and 79.7% of that was branch conditions — two `case`
  statements of 24 and 25 arms re-evaluating their scrutinee up to 25 times per call.
  **7.06 s → 5.24 s (−25.7%), digest unchanged.** Together with the compiled-body change
  above, `keccak_f.sv` is **8.11 s → 5.24 s (−35.4%)**.

  ⚠️ Real and string scrutinees are still skipped (the capture net would need
  `NetKind::Real`/`String`) and neither shows a measured difference today.

  Corpus 8/10 with every pinned digest matching, `examples/` 4/4 byte-identical, 6,240
  tests green. Adversarial cells over the frame path all match Icarus: recursion, two
  concurrent task activations that each suspend inside the arm they chose, a nested frame
  case, `casez` over an x/z scrutinee, and collective signedness.

- **⚠️ BREAKING: two drivers on one variable is now an ERROR (`VITA-E3001`).** IEEE
  §9.2.2.2 says a variable written by `always_comb` may have no other driver, and a
  declaration initializer is one — so `logic rdy = 1'b1; always_comb rdy = …;` is a
  multiple-driver design. vita reported it as a warning and ran anyway, which meant the
  design was green in the development loop and stopped xrun's elaboration (`*E,MULAXX`)
  at sign-off. It now stops the run. Measured on the workload corpus: **8/10 unchanged,
  every pinned digest matching, zero designs newly rejected**; `examples/` 4/4 unaffected.

  ⚠️ **`always_comb` only — `always_ff` and `always_latch` are NOT included, and an
  external report asking for them was measured and declined.** The report's ground was
  that the clause "does not vary by block kind". It does. One kind per file, verilator
  5.050 `--lint-only -Wall`: `always_comb` gives **MULTIDRIVEN** (citing IEEE 1800-2023
  §9.2.2.2), while `always_ff` and `always_latch` give **PROCASSINIT only** — a style
  note, not a driver ruling. iverilog says nothing about any of the three. The split is
  what the rule is for: `always_comb` models combinational logic, whose output must be a
  function of its inputs at all times, so any other write destroys the property the
  procedure asserts; `always_ff` models a REGISTER, and a declaration initializer is that
  register's power-on value. `logic [7:0] c = 0; always_ff @(posedge clk) c <= c + 1;` is
  the ordinary FPGA initialization idiom.

  ⭐ The widened version was built and reverted, and the thing that refuted it was this
  repository's own `obs_procs` fixture — written in exactly that idiom, and it stopped
  elaborating. **A working test design breaking is evidence AGAINST a new rejection, not
  for it.**

  ⚠️ Plain `always` is out too, for a different reason: `logic clk = 1'b0; always #5 clk =
  ~clk;` is the clock generator every testbench has, and the clause reaches only the
  inference procedures. So are `initial` and `final`.

  ⚠️ **Promoting a diagnostic is the one ladder move that can DESCEND**, so the false
  positive it had was closed first. The detector is the definite-assignment write walk,
  which over-approximates on purpose (name-based; an unresolved call writes everything)
  because it was built for accept gates — and it flagged a module variable that nothing
  writes when an `always_comb` declared a block-local SHADOW of the same name. A procedure
  declaring its own `name` is now skipped for that name; a write reaching the variable
  through a task's `inout` actual is still a driver.

  ⚠️ **There is no opt-out.** `-Wno-<CODE>` suppresses Warning/Info diagnostics only
  (measured: `-Wno-E3001` leaves the error standing), so a design with two drivers on a
  variable stops elaborating. That is the same answer xrun gives.

- **A hierarchical reference could not name a generate block, unless you spelled the index.**
  A singleton generate scope (`if` / `if…else` / `case` / bare `begin : g`) is stored as
  `g[0]`, and the bare-label mapping onto it ran for the LEADING path segment only. That is
  fine for a same-module reference, where the block IS the leading segment (`gblk.x`), and
  exactly wrong one dot further out: `u.gblk.x` commits `u` as the scope and then looked up
  the literal `u.gblk.x` while the net lives at `u.gblk[0].x`. 19 census cells — all four
  spellings × net / localparam / instance-inside × read / write, plus depth 2 — E3010 in
  vita, correct in Icarus.

  ⭐ The report said "generate blocks"; the measurement said one axis. `for`-generate
  references (`u.g[0].x`) already worked, so did the indexed spelling of a conditional
  block, and so did the bare spelling from inside the same module — the last of these has
  been pinned and green since the initial commit, which is why the cross-instance family
  stayed invisible.

- **A named generate-`case` block minted no scope at all.** The parser's case-item arms
  called `parse_gen_branch().1`, keeping the items and discarding the label, where the `if`
  and `for` arms bind it. Its members therefore landed in the ENCLOSING scope: `u.g.x` and
  `u.g[0].x` were both E3010 (the one generate kind no spelling could reach), and when the
  name collided with a parent declaration the design was rejected outright with E3009
  `redeclared` though Icarus and Verilator both run it. The labelled body is now re-wrapped
  as the `GenItem::Block` the elaborator already knows how to scope, so `label[0]` has one
  spelling and no AST field was added.

  ⚠️ A bare label on a `for`-generate stays loud at EVERY trip count (§27.4 makes those
  blocks an array). The one-trip case is the trap: it leaves exactly the `g[0]` a
  conditional block leaves, so a fallback keyed on storage alone accepted it and would have
  begun failing the day a parameter moved from 1 to 2.

  `format_version` unchanged at 29 — the loop-label record is elaborate-side and never
  serialized.

- **A 2-state cast paid for bits its operand did not have.** Round 35 stopped nested casts
  from multiplying; a single cast still expanded to one `CaseEq` per bit of the **target**
  type, so `int'(nb)` on a 4-bit `nb` built 32 terms of which 28 selected bits of a known
  zero-extension. A widening cast now coerces at the **operand's** width and extends
  afterwards — provably the same bits (an unsigned extension is literal zeros, a signed one
  replicates a sign bit that coercion has already forced to 0 or 1).

  Measured on the reporting design's own repro, release, interleaved: **69.6 s → 6.7 s
  (10.4×)**, stdout byte-identical. Fan-out for a 4-bit operand: `int'` 32→4, `longint'`
  64→4, `shortint'` 16→4. The two no-cast controls did not move, which is what shows the
  win is the cast and not a global effect.

  ⚠️ **The reorder introduced a silent-wrong and it was caught by measuring its own
  premise.** The equivalence argument says "the operand's width", but the code asked
  `ir_bits_of(e).unwrap_or(32)` — and a deferred hierarchical reference has no width yet, so
  `longint'(u1.w40)` on a `logic [39:0]` silently dropped its top 8 bits at exit 0. **A green
  6,185-test suite and a green 90-cell three-way sweep both passed over it**, because every
  operand in both had a declared width. Now gated on the width being *known* and pinned.

  ⚠️ Still open, with the numbers, in ROADMAP §2: a same-width `int'(f())` names `f` 32 times
  against Icarus's 1. This removes paying for bits the operand does not have; it does not
  remove paying per bit.

- **A 2-state cast named its operand once per declared bit.** `int'(e)` is lowered into
  a `Concat` of one `CaseEq(Select(e, i), 1'b1)` per target bit, and the engine walks
  that DAG as a tree — so an unguarded `keyword'(e)` cast multiplied the cost of
  evaluating `e` by the cast's declared width, and nesting multiplied again. Counted
  exactly, by putting a `$display` inside the operand:

  | cast | operand evaluations, before | after | Icarus Verilog 13 |
  |---|---|---|---|
  | none | 1 | 1 | 1 |
  | `byte'` | 8 | 8 | 1 |
  | `int'` | 32 | 32 | 1 |
  | `longint'` | 64 | 64 | 1 |
  | `int'(int'(x))` | **1024** | **32** | 1 |

  ⭐ The discriminator is 2-state-ness, not width: `integer'` and `int'` are both 32-bit
  and signed, and differed by **27×** in wall clock on one triple-nested `always_comb` —
  `integer` is 4-state, so no coercion is built for it at all. At around five levels of
  nesting, `velab` **alone** ran past 60 s on a twenty-character expression.

  The fix is the guard the sibling coercion site already had: the inline path's
  formal binding calls the same routine and gates it on "can this operand actually carry
  an x or z", with a comment recording the same measurement. The cast path simply never
  got it. Measured end to end on the reporting design, release, interleaved:
  **8.6×–542× faster** with byte-identical output, and 64 cast cells over x/z-carrying
  operands print identically before, after, and under live Icarus Verilog.

  ⚠️ **This does not make the evaluation count correct**, and the gap is recorded rather
  than glossed. A single `int'(f())` still calls `f` 32 times where Icarus calls it once,
  because a call is conservatively treated as possibly-unknown; a widening cast over a
  call still fans out to the wider width. What was removed is the *multiplication* under
  nesting. If your design casts an expression with a side effect — `int'($random)` is the
  canonical one — the count is still wrong; see ROADMAP §2.

- **`--obs-procs` profile rows of `kind: "port"` had no `file:line:col`.** On a reporting
  design that was 1,267 rows and 51% of all evaluations — the largest category in the
  profile, and the one a reader could not act on, since `scope` only narrows to an
  instance and one instance can carry dozens of ports. Each row now reports the location
  of its port connection in the parent's instantiation, **including the column**, so
  several connections written on one line are told apart. A `.*` wildcard connection
  still reports `("", 0, 0)`: it synthesizes one connection per port from no source text
  of its own, and pointing it at the nearest real token would be a location that does not
  survive being followed.

- **`--obs-procs` and `--obs-procs-time` were missing from `vita --help`.** They worked
  and were documented in the manual, but a reporter reading `run.json`'s `"processes":
  null` concluded the feature was unimplemented. A third flag, `--probe-file`, was
  missing too, and four rows were absent from the manual's flag table. A new test now
  extracts the flag literals from the argument parser's own match arms and asserts every
  one appears in `--help`, so the next undocumented flag is a red test rather than
  another external report.

### Changed

- **A size cast's sign seal no longer evicts its expression from the compiled lane (R8).**
  `expr_cast` wraps every `n'(e)` result in `$signed`/`$unsigned` — a stamp, not a
  computation — and the compiled lane had no arm for it, so a cast anywhere in an
  expression sent the whole expression to the generic evaluator. An external reviewer took
  **14,616,553** of those in a workload whose source never writes `$signed`.

  Measured here: a 1.6M-iteration cast loop was **0.678 s sealed against 0.480 s unsealed —
  the seal was 29.2% of the run**. With the arm the two are equal (0.332 s each).

  ⭐ It needed no relaxation of the lane's uniform-sign gate, which is where this looked
  like it was heading. The seal's operand is evaluated **at its own width and its own
  sign** — that is what the seal is for — so the child compiles at the sign it already has
  and `$signed(<unsigned expression>)` admits both halves.

  ⚠️ The arm is written out rather than routed through the existing self-determined
  widening path, because the fill rules differ: `$signed` sign-fills iff the CONTEXT is
  signed and `$unsigned` always zero-fills, neither reading the operand's own sign, where
  the generic rule is `operand.signed && context.signed`. Reusing it would have filled
  `$signed(<unsigned>)` wrongly in a signed context.

  ⚠️ **Our corpus barely moves** — every workload is inside ±1% in both interleave orders,
  which is the same thing §4.5.396 measured when it reverted a related relaxation: this
  shape is not in our designs' hot loops. It is in the reviewer's, 14.6 million times.

  Corpus 10/10 byte-identical; a 768-cell sweep over source sign × cast width × destination
  sign/width agrees with iverilog cell for cell; the untouched VM and interpreter agree.
  Because the seal compiles to **no ops at all**, a value differential cannot see whether
  the arm fired, so it ships with a test that compares the sealed and unsealed programs'
  op counts.


- **Most compiled programs are one instruction, and now they skip the interpreter.** Asking
  whether machine-code generation should be reopened turned into a distribution question:
  how many operations does a compiled program actually execute? ⭐ **Of the programs that
  run, 56–86% are a single `Load` or a single `Const`** (serv 56.4%, picorv32 60.0%, biriscv
  72.5%, aes 85.9%). Each paid a scratch clear and reserve, a loop set-up, one match
  dispatch, a push and a pop — to read two adjacent words.

  `WProg` now recognises that shape once, at compile time, and `run` answers it directly.
  The collapse is exact on both lanes rather than a heuristic: a single `Load` yields
  `(buf[vi], buf[vi+1])` from the 4-state executor, and the 2-state lane only takes its arm
  when the unknown word is zero, so both give the same pair; a single `Const` is the same
  argument with `two_state` already false whenever the constant carries an x.

  Measured, both interleave orders, min of three: **serv −2.5%/−2.1%, picorv32 −1.6%/−2.1%,
  biriscv −1.3%/−1.2%**, keccak −0.6%/−0.1%, and aes +0.2%/+0.5%.

  ⚠️ The obvious explanation for that aes number is wrong, and the measurement says so: aes
  has the **highest** single-instruction rate in the corpus (85.9%) and keccak the lowest
  (26.6%), yet aes is the one that regresses. The predictor is not the rate but the number
  of executions — the saving is per-run, and aes runs about 2 million programs where serv
  runs 88 million, because aes spends its time inside frame calls instead. At that surface
  the residual reads as code layout, not as the added branch.

  Because this is a pure performance change, the differential suite is blind to it by
  construction — the fast arm returns the same value the operations return. It therefore
  ships with a test that asserts the classification separately from the equivalence, so a
  lane that silently stopped firing cannot pass.

  Corpus 10/10 byte-identical.


- **The hottest reader stopped handing out a reference count.** `k_eval_for_lvalue` — the
  continuous-assign settle's evaluator, reached 61 million times on serv, where the settle
  is **45% of the whole run** — looked the compiled program up with `wprog_for`, whose
  signature forces an `Rc::clone` on every hit so the caller can run outside the cache
  borrow. ⭐ The version that runs INSIDE the borrow (`run_cached_wprog`) already existed,
  built for a different caller and citing its own measurement; this reader had never been
  routed through it.

  The `Value` is now stamped from the requested `(width, signed)` instead of the program's
  own, and those are the same values **by construction**, not by coincidence: `compile`
  stores its arguments verbatim and a cache hit requires the slot to match the same key, so
  no path can return a program compiled for a different one.

  ⚠️ The precondition — that running inside the borrow cannot deadlock on a program that
  reaches back into the cache — is structural rather than argued: `WProg::run` takes only
  the arena and a scratch buffer, so re-entry is unrepresentable.

  Measured, interleaved in both orders (min of three): **serv −0.7%/−0.6%, keccak
  −1.3%/−0.6%, biriscv −0.3%/−0.6%**, aes noise (sign flips), picorv32 inside the ±1%
  position band. ⚠️ Worth saying plainly: the lookup profiles at 2.4% and this recovered
  about a quarter of it — the refcount pair was the cheap half, and the `RefCell` borrow,
  the bounds-checked index and the key comparison are all still paid per evaluation.

  Corpus 10/10 byte-identical.


- **The scheduler's dirty-net set is a two-level bitmap, so the per-delta sort is gone.**
  The set was a `Vec<u32>` push-list beside a parallel `Vec<bool>` flag array, and every
  delta paid `sort_unstable()` to put it back in ascending order. ⭐ The reason was written
  in the code's own docstring — *"ascending, not write order: the engine sorts to reproduce
  the order its old full-table scan produced"* — so the sort existed to BUY BACK an order
  an earlier implementation got for free. A bitmap is that full-table scan, compressed:
  membership is a bit, so ascending is a property of the traversal and there is nothing
  left to recover. The same change removes the flag array (membership had two
  representations that had to agree), makes the write funnel's `note_change` a single
  `|=` instead of a branch plus a `Vec` push, and turns `arm_t0`'s rollback from
  `split_off(mark)` into `bits &= snapshot`.

  The second level — one bit per WORD — is what keeps it honest on a large design: a drain
  visits only words that actually hold a dirty net, never `nets/64`, and an empty delta
  costs `nets/4096` loads. Sizes were measured before building: the dirty set averages
  1.5–10.8 nets over designs of 36–1611 nets, and 18–32% of deltas are empty.

  The continuous-assign worklist got the same treatment, and there the `ca_always` set is
  unioned INTO the worklist before the drain rather than appended after it — which is what
  lets `sort_unstable(); dedup()` go from the settle fixpoint too, since a bitwise union is
  idempotent.

  ⚠️ **The trade is real and it is not free everywhere.** A bitmap pays a fixed cost per
  drain to delete an `O(d log d)` sort, so it wins where `d` is large and loses marginally
  where `d` is tiny. Measured, interleaved in both orders (min of three, sign consistent in
  both directions on every design): **serv −2.9%/−4.6%**, picorv32 −1.1%/−0.6%, biriscv
  −0.3%/−0.8%, and against that **aes +0.3%/+0.3%** and **keccak +0.6%/+0.5%** — keccak
  being 36 nets with an average of 1.5 dirty, where the old sort was already a no-op. Both
  regressions come from the cont-assign half, which is also where most of serv's win is.

  Output is unchanged: all ten corpus workloads are byte-identical to the previous build,
  and the untouched VM and interpreter backends still agree with the compiled one. A design
  past 4096 nets — the second summary word, which no corpus workload reaches — is pinned to
  iverilog.


- **Nothing shipped for the compiled lane's sign admission, and the reason is a
  measurement I got wrong.** After the leaf exemption, the gate had only moved up — to
  6,425,888 requests from four ternary nodes on one design. Removing the sign half
  outright is a change this project built, measured sound, measured 1.00× and reverted in
  August; that measurement was over two designs and the corpus now has eight, so the value
  question looked re-askable.

  It was built and it is sound: the backend's own battery grew 8,225 → 8,260 admitted trees
  and 45,180 → 48,660 widening programs, all value-identical to the generic evaluator, and
  the adversarial review measured ~330,000 cells with the two binaries byte-identical
  everywhere and all ten corpus workloads byte-identical. ⭐ It fires hard where it applies:
  13 of 14 hot shape families timed at 2.1×–4.7×.

  ⚠️⚠️ It is still 1.00× on the corpus, and was reverted again.

  ⭐⭐ What is worth recording is that **the first measurement said −4.5% and was wrong**,
  and two independent verifiers caught it. The method was the defect: alternating the two
  binaries by copying each into the same path and always running one first. Reversing the
  order reverses the sign of the answer — first-order gives "0.2% slower", reversed gives
  "1.1% faster" — so the true delta sits inside a ±1% position bias. This is the second
  time in one session that a copy-then-time A/B misled this project. **Interleave in both
  orders, or what you are measuring is first-versus-second.**

  The August verdict now stands on eight designs instead of two, with the qualification the
  queue line should carry: the admission is worth 2–4× on mixed-sign expression trees, and
  those are not in these designs' hot loops.

- **The compiled expression lane refused a signal read whenever the context's signedness
  differed from the net's, at equal width — where the bits are the same either way.**

  ⭐ A corpus-wide representation census came first, because the premise needed testing:
  VCS is a 4-state simulator and it is fast, so "4-state is why we are slower" cannot be
  right — 4-state doubles the DATA. Of vitamin's 72-byte value, **16 bytes are the 4-state
  data**; the other 56 are width, signedness and flags, which a compiled simulator bakes
  into generated code as literals. Counting every value the evaluator returns across all
  eight running workloads, **83.9% to 100% are simultaneously definite and at most 64
  bits** — geometric mean 95.7%. That is exactly the shape the compiled lane already
  carries (16 bytes; 8 in its two-state lane). The representation is in the tree; the gap
  is coverage.

  So: a fresh execution-weighted decline census, which put **6,600,872 requests from
  exactly two expressions** on one gate in `darkriscv` — 92% of that design's declines.

  ⚠️ Dropping that gate's sign half for EVERY node was built, measured sound, measured
  1.00× and reverted once before — over picorv32 and keccak, which the record says.
  `darkriscv` was not in that pair, and this corpus exists to break exactly that trap.
  Only the LEAF exemption is taken here, on the ground that the arm never ASKS: no exit of
  it reads the signedness, directly or through a mask.

  ```text
    picorv32 -3.4%   darkriscv -1.6%   biriscv -1.6%   serv -1.2%   sha256 -0.9%
  ```

  every pinned corpus digest unchanged. ⭐ The corpus deltas understate the lane: on hot
  single-shape designs the review measured **4.8×** for a mixed-sign expression tree,
  **2.0×** for `signed ^ unsigned` and **2.3×** for a signed memory read through a runtime
  index. Those shapes are a minority in the corpus, not in the lane.

  Adversarial 2-lens review: no BLOCKING. The differential lens was CLEAN over **~46,000
  cells** — every operator at thirteen widths in all four sign combinations, the widening
  composition, every net kind, 9,360 x/z cells against iverilog, 24,000 fuzzed mixed-sign
  trees — with all ten corpus workloads byte-identical. Its one NIT was mine: the comment
  named only the constant-index half of the arm, while the runtime-index half is admitted
  too and is the only op here that can move a DIAGNOSTIC. Corrected, and pinned.

  ⚠️ Re-censusing after the change shows the gate did not disappear, it MOVED UP: the same
  test now fails at four `Ternary` nodes for 6,425,888 requests, because the gate is
  per-node and a parent inherits nothing from an admitted child. That is the reverted
  set-wide relaxation's territory and is filed rather than taken.

- **The compiled expression backend refused any value whose width differed from its
  context, and that was 84% of its declines.** An execution-weighted census of `wprog`
  declines on the three corpus designs that have no frame bodies — the ones a frame arena
  would do nothing for — put 273k of darkriscv's 325k declined requests on comparison
  operands of unequal width, and most of the rest on a narrower `Signal`, `!` or select
  meeting a wider context. serv and picorv32 have the same two families at the top.

  ⭐ The work-list was far smaller than the request counts suggest: the compile cache runs
  the compiler once per `(expression, width, signedness)`, so 241k requests is **7 distinct
  expressions**.

  A narrower node is now admitted, and *how* is decided by the LRM's sizing rule rather
  than by the width: a **self-determined** node (a leaf, a select, a concat/replication,
  and every one-bit result — comparisons, `&&`/`||`, `!`, the reductions) is compiled at
  its own width and converted on the way out; a **context-determined** operator (`~`,
  unary `-`, the bitwise binaries, `+`/`-`, the shifts, `?:`) is computed at the context
  width. A comparison's operands are sized to `max(self-width)` with their pair signedness,
  which is §11.8.1 and is what the generic evaluator already did.

  Sign extension calls the same `resize_word` the generic path reaches through
  `Value::resize`, so the one conversion this backend emits is not a second spelling of the
  semantics. Zero-extension emits no instruction at all. Truncation still declines.

  ⚠️⚠️ **`self-width < context` does NOT mean "fold narrow, then extend."** That holds only
  for a self-determined node. The first version applied it everywhere and
  `logic [7:0] s = v[8:11] + 4'd1` became **0** instead of **16** — 15 + 1 folded at four
  bits. A pinned test caught it, and it is why the classification is an exhaustive match
  over the operator enums rather than a catch-all: a new operator must not inherit a
  sizing rule.

  ```text
    darkriscv  -6.2%      serv  -2.7%      picorv32  -1.8%
    aes / keccak / keccak-arr: flat (their cost is inside frame bodies)
  ```

  every pinned corpus digest unchanged, and darkriscv moved from parity to **1.08× ahead**
  of Icarus Verilog. The backend's own differential battery grew from 7,960 to **8,225**
  admitted trees and gained a widening sweep of **45,180** programs, every one
  value-identical to the generic evaluator.

  Adversarial 2-lens review: no BLOCKING. The differential lens was CLEAN over ~100,000
  generated cases — including exhaustive 64×64 value sweeps for comparisons, every 4-state
  value pair at small widths, and 1,130 fuzzed deep-tree designs — with the corpus
  byte-identical. Its three NITs were all stale documentation this slice left behind, now
  corrected. ⭐ Its fuzz also turned up a **pre-existing** wrong answer unrelated to the
  change: a comparison does not push its unsignedness down into its operands, so
  `(b >>> 4) > 8'd100` with `b = 8'shB3` is 1 in vitamin and 0 in both oracles. Reduced to
  a two-operator repro, pinned as it stands, and filed.

- **Every frame call rebuilt its local window from the IR, and one whole class of call
  built one it then threw away.** All three frame-entry sites — `run_frame_call_with`,
  `run_task`, `enter_task_frame` — opened with the same six lines: a `Vec` allocation,
  `locals_len` `Value` constructions from `ir.nets[..].init`, and a `free` at the pop,
  **per call**, for a list that is a pure function of the IMMUTABLE IR. `keccak`'s
  `rotl64` is called millions of times; `aes` has 18 frame bodies.

  It is now a per-function template built once at elaboration-time routing setup, plus a
  capacity-capped free-list of retired windows: `clear()` + `extend_from_slice(template)`
  reuses the allocation and restores every slot to its declared default.

  ⭐ And the arm for a function whose locals are all STATIC — which is what a plain
  non-`automatic` Verilog function is — built the window on every call and handed it to
  `static_store.entry(func).or_insert(fresh)`, which **drops it on every call but the
  first**. The entire per-call window cost, paid for a value nobody reads.

  Separately, the static slab was a `BTreeMap<u32, Vec<Value>>` whose stated reason was
  determinism — but the key is a dense `FuncId`, so a `Vec` indexed by it is deterministic
  BY CONSTRUCTION and costs an index instead of a tree descent. Nothing iterated it and it
  is never serialized, so the map bought nothing the index does not.

  ```text
    keccak     4.437 s -> 4.097 s   -7.7%      biriscv     4.080 -> 4.021   -1.4%
    aes        2.865 s -> 2.670 s   -6.8%      serv        7.883 -> 7.847   -0.5%
    keccak-arr 13.420  -> 12.952    -3.5%      darkriscv   7.094 -> 7.135   +0.6%
    sha256     1.335 s -> 1.291 s   -3.3%      picorv32    4.721 -> 4.617   -2.2%
  ```

  every pinned corpus digest unchanged.

  ⚠️ The load-bearing rule is that a window is recycled ONLY from a pop that provably
  DROPS it. `stash_windows_in` also pops `frame_stack` — but it MOVES the window into a
  `FrameRec` and pushes it back when the activity resumes, so recycling one of those would
  hand a LIVE window to the next call, with no loud symptom. Only the two synchronous
  `&self` executors' terminal pops retire; the Case-B fork-in-frame window, which is moved
  into the `frame_windows` arena and outlives the call, is never pooled either.

  ⚠️ `clear()` before the refill is what makes an unwritten local read as its DEFAULT
  rather than as the previous activation's value — an `integer` reads X, an `int` reads 0,
  a `string` reads `""`. That is the property `crates/cli/tests/frame_window_reuse.rs`
  pins, since a reuse bug is invisible to a wall clock and to a final-value assertion that
  never calls the function twice.

  Adversarial 2-lens review found **no BLOCKING**: the differential lens ran ~624 designs
  across all three backends (~1,870 PRE/POST pairs) with zero output and zero exit-code
  differences, all ten corpus workloads byte-identical, VCD bytes identical, and staged
  `vcmp→velab→vrun` identical; the soundness lens censused all five sites that remove an
  entry from `frame_stack` and confirmed the two that retire are terminal — checking, rather
  than taking, `run_task`'s docstring claim that a suspendable task never routes there.
  Its one NIT proposing a third retire site was refuted by measurement: the stated harm
  mechanism did not reproduce and the ceiling on a design engineered to maximise the path
  was 1.2%, below noise.

- **The default backend allocated two `Vec`s per DELTA, and threw a third buffer's
  capacity away on every continuous-assign fixpoint pass.** `native::run::propagate` runs
  once per delta — 5.5 M times on picorv32, 7.0 M on serv, ~15 M on sha256 — and opened
  with `let mut changed = Vec::new(); … let mut woken = Vec::new(); let mut clocked =
  Vec::new();`. The vectors are TINY, median 2 to 8 entries, which is not a reason to
  leave them alone but the reason they cost so much: each is a `malloc(48)`, one to two
  `realloc`s through capacity 4/8/16, and a `free`. Caller attribution of
  `alloc::raw_vec::finish_grow` put `simulate←propagate` at **74.9% of all `Vec` growth
  in the process** on sha256, 65.5% on picorv32, 44.2% on serv.

  Separately, `settle_cont_assigns` built its visit list with `mem::take(&mut ca_dirty)`
  and then dropped the taken buffer, leaving `ca_dirty` at capacity **zero** so every
  later `note_change` push regrew it from scratch — `note_change`'s push line alone
  measured 6.2% of serv.

  ⭐ The interpreter has done the take/restore since its own measurement, with the reason
  written down (`sched/propagate.rs`: *"a fresh Vec pair per call was measurable allocator
  traffic"*) and four named scratch fields behind it. The DEFAULT backend never got it, so
  the reference implementation was in the sibling all along.

  ```text
    serv       9.234 s -> 7.861 s   corpus ratio vs iverilog 0.80x -> 0.92x
    sha256     1.460 s -> 1.345 s                            2.85x -> 3.07x
    picorv32   4.847 s -> 4.564 s                            1.50x -> 1.55x
    darkriscv  7.573 s -> 7.184 s                            0.96x -> 1.00x  (parity)
    biriscv    4.187 s -> 4.175 s      aes / keccak / keccak-arr    flat
  ```

  every pinned corpus digest unchanged. Geometric mean against iverilog is now **1.51×**
  over the eight workloads that run and **1.86×** over the five third-party designs that
  made up the 1.60× quoted in August. ⭐ `darkriscv` reaching parity matters more than the
  percentage: it is the workload the tracker named as the next thing to measure *because
  it loses for a reason the arena hypothesis does not explain*, and it got there without
  anyone looking into it.

  ⚠️ Three traps, each of which silently undoes the fix with no wrong-answer symptom:
  `for p in woken` iterates BY VALUE and consumes the buffer (now `drain(..)`);
  `propagate`'s early return on an empty changed set is the arm it takes MOST often, an
  idle delta, so failing to restore there re-allocates on the next one; and
  `settle_cont_assigns` has two `return`s inside its fixpoint loop.

  ⚠️ The row this came from named the wrong file and the wrong mechanism. It pointed at
  `sched/propagate.rs`, which is the interpreter and is already correct, and it blamed a
  `chunks[0].clone()` in `k_schedule_nba_scalar` — measured: `LvalChunk` is 32 bytes of
  `Copy` fields, its clone allocates nothing, and it is 0.36% of any design. That
  candidate is priced out and struck.

  Adversarial review: 0 BLOCKING across 1,482 differential cells — 10 corpus workloads at
  full N, 130 generated designs, 100 designs whose observable is the WAKE ORDER of up to
  nine processes on one net, plus clocking blocks, `force`/`release`, `wait` predicates
  and an F4016 oscillation — all three backends, with stdout, exit code, VCD, FST, `.vu`,
  `.velab` and the staged path byte-identical.

- **A whole-net read at its own width made three `Value` moves to perform two stores.**
  `Value::resize_keep_sign` — the function every whole-net read goes through — combined the
  signedness, called `resize`, and then re-stamped the signedness. At EQUAL width, which is
  the common case, `resize`'s own arm does nothing but drop `is_str` and return, so the call
  was a 72-byte copy in and a 72-byte copy out to accomplish two field writes. It now
  answers equal width itself.

  ```text
    bench/keccak, N=2000, interleaved, first round discarded
    keccak_f.sv       5.36 s -> 4.44 s   -17.2%
    keccak_f_arr.sv  15.87 s -> 13.70 s  -13.7%
    corpus            aes -16% · biriscv -15% · darkriscv -11% · keccak -18%
  ```

  Digests unchanged everywhere; `picorv32`, `serv` and `sha256` are flat, as expected —
  they spend their time elsewhere.

  ⭐ The collapse is EXACT rather than usually-exact, and that is the whole correctness
  argument. Reaching the arm guarantees `!is_real` and `!is_str` (both return above it), so
  over all six fields: `val`/`unk`/`width` are untouched on both paths; `signed` was
  `(signed && ctx)` and then **unconditionally** `= ctx`, so the first write was dead and
  nothing reads it in between (`resize` consults `signed` only to sign-fill, which needs an
  extension); `is_real` is false and neither path writes it; `is_str` is already false, so
  `resize`'s `is_str = false` was a no-op. The arm keeps that store anyway, to mirror
  `resize` and to make the `is_str` early return above it load-bearing rather than
  incidental — a reorder would start it doing work, and a test pins that.

  ⚠️ It inherits `resize`'s proof obligation along with its shape: a `Value` is canonical by
  construction, so the arm re-establishes nothing, and the `debug_assert!(is_canonical())`
  is what makes a producer that forgets fail loudly in debug rather than reach here
  unnoticed.

  ⚠️ **Three experiments on the same axis are recorded so they are not retried.**
  `#[inline]` on `resize` alone: 0% — LLVM declines a function that size. Shrinking
  `Words::Inline`'s `len` from `usize` to `u8`: **0 bytes** — no niche optimisation survives
  the enum tag against `Vec`, so `Value` stayed 72 bytes. And one that measured −1.5% and
  then reversed sign: splitting `resize`'s >64-bit tail into an `#[inline(never)]` helper was
  worth −1.5% against the OLD baseline and **+3.2% against this one**, because the
  equal-width arm removed the calls it was helping.

  Adversarial review: 0 BLOCKING across ~4,000 PRE/POST cells, 2,248 cross-backend
  equivalence checks, corpus 10/10 with every pinned digest, and byte-identical stdout,
  VCD, FST, `.vu`, `.velab` and staged output. `run.json` matched on every semantic field
  including `codegen` and `native`, so no compile decision moved. Its findings were a
  mangled assert string, an overstated comment, and — the one that mattered — that the arm
  had **no test at all**; there is now a parity cell that writes the old path out longhand
  and compares, killed by a mutation of the sign collapse.


- **A user-function call no longer refuses the process body that holds it.** `is_codegen_able`
  recorded `user_call_in_expr` for any body reaching an `Expr::Call`, and the whole body —
  every statement in it, call-bearing or not — fell to the uncompiled walk. The reason
  recorded for that exclusion described a two-backend world: it said the frame evaluator
  "runs ONLY on the `&self` interpreter read path" and that "the interpreter is then the
  SOLE executor of any Call", neither of which has been true since `NativeKernel::eval_call`
  wired the tier-3 route. Nothing in the op stream evaluates an expression — every op hands
  an ExprId to a `Kernel` method, and each of those declines a call one level down to the
  generic evaluator that has always run it.

  Measured on `bench/keccak`: `keccak_f.sv` **8.11 s → 6.91 s (−14.8%)** and `keccak_f_arr.sv`
  **17.24 s → 15.37 s (−10.9%)**, both digests unchanged. Corpus 8/10 with every pinned
  digest matching, `examples/` 4/4 byte-identical, and a 24-cell call-shape battery
  (blocking / NBA / branch condition / system-task argument / ternary / `&&` / recursion /
  `$fatal` inside / nested / lvalue index / NBA transport delay / `force`) identical
  PRE-vs-POST, 16 of whose cells actually changed `able` — a cell that does not move
  measures nothing.

  ⚠️ This does NOT reach a frame call in a CONTINUOUS ASSIGN, which is a different path
  (`settle_cont_assigns`, never `is_codegen_able`). Measured on the shape an external
  report identified as its single largest cost — `assign w = {128'd0, zpad(src, nb)};` with
  a looping `zpad` — the time is unchanged. That axis is open.

  ⚠️ Also unchanged: the callee body itself. `frame_bodies` still counts every subroutine,
  and each one still runs on `SimState::run_frame_call`, the generic `Value` tree-walk.
  `crates/cli/tests/perf_call_regime.rs` carries the paired benchmark and pins both facts.

### Added

- **`run.json` now carries per-builtin evaluation counts and time** under `--obs-procs` /
  `--obs-procs-time`, as a `builtins` sibling of `processes`. A single expensive process row
  splits into "simulator primitives" vs "your RTL": `$fgets`, `$sscanf`, `$fdisplay`,
  `.push_back()`, `.size()` and the rest each get `calls` and (when timed) `time_s`.

  The convention is stated **in the file**, not just in a doc: `attribution: "self"` means a
  row excludes builtins nested inside it, and `included_in_processes: true` means that time
  is already inside the process row — so the two arrays must never be summed. Verified on a
  nested `$fdisplay(fd, "%s", $sformatf(…))`, where an inclusive convention would have summed
  past its own parent.

  Instrumentation covers all four seams a builtin can reach the engine through, including the
  synchronous `&self` frame executor, which does not go through the task dispatcher — without
  that arm a `$display` inside a subroutine body would have been silently absent. Cost when
  not requested, measured on a constructed worst case (3M pure system-function evaluations in
  a loop): **+0.86%**, inside the measurement noise of a control that touches none of the
  seams.

### Documentation

- **Every published performance number was re-measured (2026-08-28).** The two changes
  above move exactly one shape, and the corpus is the only place that could say so. On the
  same machine, release builds, interleaved samples with the first round discarded:
  `keccak_f.sv` **8.11 s -> 5.41 s (-33%)** at an unchanged digest, carrying that corpus row
  from 1.10x to **1.72x faster than iverilog**; `keccak_f_arr.sv` did not move, because the
  per-call frame-local array it exists to measure is a different cost, and it remains the
  corpus worst case (0.57x). Nothing else moved beyond run-to-run noise. Corpus 8/10, every
  pinned digest matching.

  The README table is rewritten from the new measurement — Verilator 6.8 us per Keccak
  permutation, vitamin 305 us without subroutine calls, 2 700 us with them, iverilog
  4 655 us — and now states the call cost as what it is: **8.9x on the same algorithm**,
  measured against the flat spelling of the identical design. `docs/study/03` gains the
  re-measured cross-corpus table, and `serv` appears in it for the first time (0.78x); it
  began running only in §4.5.382, so the five-design geometric mean is reprinted beside the
  six-design one to keep the two dates comparable. `bench/keccak/RUN.md` carries the raw
  four-tool numbers, all four agreeing on the published Keccak digest.

- **The codegen-discriminator note is corrected a fourth time, and this time the framing
  changes rather than a row.** The 2026-08-25 revision already recorded that `able` is
  anti-correlated with speed. A round-35 report asked, on the strength of a −30% A/B on
  its own design, for the inliner to be *widened* to control-flow bodies. Measured, the
  request is the wrong direction on the design that motivated it:

  | routing of the report's own `idx()` | wall |
  |---|---|
  | frame call (today) | 0.27 s |
  | hand-written source text (what they measured) | 0.83 s |
  | **vita's own inline fold** | **26.9 s** |

  Their hand-inlined file is *source text*, which has no formals — so it never pays the
  formal-binding coercion that vita's inliner would. `idx`'s formals are `int` and
  `int unsigned`; binding a possibly-unknown actual to a 32-bit 2-state formal is the
  same per-bit fan-out described above, and it lands **98×**. The inline path's upside is
  capped at 1.4–1.6× (one saved frame call) and does not grow with body size; its
  downside is unbounded — measured 335× on a six-statement body and 31,000× on a
  twenty-statement one, from the fold's expansion factor alone.

  Also measured and rejected: opening the bytecode VM's `Terminator::Call` refusal. The
  VM and the interpreter are within 1% on these bodies (their cost is expression
  evaluation, which the VM delegates back to the kernel), and the **default** backend
  already runs call-bearing bodies — so `codegen.able` under-reports what actually
  executes, and "able 3/5 → 1/5" does not describe the default path.

- **Throughput does not collapse with instance count.** A report observed a 5-engine top
  running ~5× slower per cycle than a single-core testbench and read it as super-linear.
  Measured over a 128× sweep, cost is a straight line — `t = 0.186 + 0.1597·N` per 200k
  cycles, every point within 3.6% of the fit, with the marginal cost per instance-cycle
  flat from N=2 to N=128. Five engines costing 5× *is* the linear prediction. Per-delta
  work is O(active), not O(design): 1,024 dead instances add 4.6% total, and that as a
  one-time step at elaboration rather than per delta.
## [0.2.0] — 2026-08-26

**The compiled backend is the product.** `native` is now the default and the only
executor a default-features build needs; the tree-walking interpreter and the
bytecode VM are demoted behind the `oracle` feature, where they exist to bisect a
suspected defect against a second and a third implementation of the same
semantics. Output is byte-identical across all three, enforced over the whole
corpus, so `--backend` is a wall-clock knob rather than a semantic one.

Since 0.1.0: **6,169 tests** (was 5,009), `format_version` 26 → 29, a ten-workload
third-party corpus pinned by SHA, FST waveforms, and thirty-odd correctness slices
driven by adversarial two-lens review against live Icarus Verilog and Verilator.

The MAJOR stays 0 while [docs/ROADMAP.md](docs/ROADMAP.md) §2/§3 carry open
correctness items. A MINOR bump does not invalidate artifacts — `verify_header`
gates on the semver MAJOR only — so existing `.velab`/`.vu` files stay valid.

### Added

- **Named and `default:` assignment patterns** (IEEE 1800 §10.9.1/§10.9.2):
  `c = '{mode: 4'h3, en: 1'b1, len: 8'd7}` for a packed struct, and
  `a = '{default: 5}` for a packed struct or a fixed-size unpacked array (any
  bounds, 1-D or multi-dimensional). They mix — `'{mode: 4'h5, default: 1'b0}`
  gives the named member its value and every other member the default. All three
  work in a procedural assignment, in a declaration initializer, and inside a
  task or function body.

  This is worth reaching for even where the positional form already worked. A
  positional pattern is coupled to the declaration order, so **inserting a member
  silently shifts every later value** — and that failure surfaces as a wrong
  result at exit 0, not as an error. The named form makes it impossible.

  `default:` is applied to each member SEPARATELY, in that member's own width, so
  on a `{logic [3:0] mode; logic en; logic [7:0] len;}` struct `'{default: 1'b1}`
  is `13'h0301` and not all-ones.

  Still loud, on purpose: an integer key (`'{0: a, 1: b}`), a type key
  (`'{int: 0}`), a replication (`'{N{e}}`), a keyed pattern whose target is a
  dynamic array / queue / packed array / subroutine argument / continuous assign,
  a member left uncovered, an unknown or duplicated member name, mixing
  positional and keyed elements in one pattern, and a call in the `default:`
  value (which would run once per member instead of once). Note that Icarus
  Verilog 13 rejects every keyed pattern outright, so a design using this form
  will not build there.

- **`--backend <interp|vm|native>`** on `vita` and `vrun` — selects which executor runs
  process bodies. **`native` is the default** and runs every design; `interp` is the
  readable reference semantics and `vm` the bytecode compiler, and both exist to bisect a
  suspected defect against a second implementation. **Output is byte-identical across all
  three**, enforced over the whole corpus by `sim-engine/tests/backend_equiv.rs`, so this
  is a wall-clock knob like `--threads`. `vcmp`/`velab` reject it: nothing in the artifact
  they write depends on the backend, and accepting it would suggest otherwise. A build
  made without the `oracle` feature has only `native`.
- **`sim_engine::codegen_coverage`** (also `run.json`'s `codegen` under `--obs-dir`)
  reports how many of a design's process templates get the compiled op-stream path — the
  rest walk the IR, on `native` as well.

  ⚠️ **Corrected 2026-08-18.** This entry used to say "Real designs measure 50–67%, the
  remainder being the `#delay`-bearing stimulus half. Writing transforms as `function`
  costs nothing: vitamin inlines them during elaborate." An external report measured
  **12–16%** on a function-heavy AES design, with **`user_call_in_expr` 87% of the
  rejections** and `delay` a rounding error — and they were right. Re-measured here, the
  discriminator is not package-vs-module.

  ⚠️ **Corrected again 2026-08-25.** The 08-18 correction replaced one wrong claim with a
  narrower one — "the discriminator is one keyword" — and a second external report
  measured that too. It is not one keyword. **Control flow in the body blocks inlining
  just as `automatic` does**, and a package-QUALIFIED call blocks it at the call site.
  Re-measured here on one call shape (`always_comb b = f(a);` + `always_ff c <= f(a);`),
  varying only the body or the spelling:

  | function form / call spelling | inlined during elaborate? | `able` |
  |---|---|---|
  | `function f(…)`, straight-line body | **yes** — no `Expr::Call` survives | 3/5 |
  | …with a local variable, or calling another function | **yes** | 3/5 |
  | …with a ternary `?:`, a concat, a part-select | **yes** | 3/5 |
  | …reading a module-level signal | **yes** (deliberate — framing would drop it from the `always_comb` sensitivity list) | 3/5 |
  | …containing `for` / `while` / `repeat` | **no** | 1/5 |
  | …containing `if` / `else` | **no** | 1/5 |
  | …containing `case` | **no** | 1/5 |
  | …containing a `$display` or any system task | **no** | 1/5 |
  | …written `return x + 1;` instead of `f = x + 1;` | **no** | 1/5 |
  | **`function int` / `function bit [7:0]` / `function byte`** | **no** — any 2-state return type | 1/5 |
  | …with an unpacked-array formal | **no** | 1/5 |
  | …whose return type is WIDER than its top-level operator | **no** — the context-width route | 1/5 |
  | `function automatic f(…)`, straight-line body | **no** — lowered to a frame body | 1/5 |
  | …with an OUTPUT formal + a control-flow body | **no** — reason `frame_call`, not `user_call_in_expr` | 1/5 |
  | `import p::*;` then `pf(a)` | **yes** | 3/5 |
  | `p::pf(a)` (qualified) | **no** — per CALL SITE | 1/5 (2/5 if only one of the two sites is qualified) |

  ⚠️ **Corrected a third time, 2026-08-26.** Two of the rows above were wrong and one
  sentence pointed the wrong way.

  * The qualified-call row said **2/5**. The refusal is per CALL SITE, not per function,
    so on this table's own two-call shape it is **1/5**; 2/5 appears only when exactly one
    of the two sites is qualified. And the route is not a resolver miss to be opened
    cheaply — `inline_pkg_function` frames it deliberately, with the reason written out
    (the inline fold evaluates the return expression at its self-determined operand width
    and resizes afterwards, so an 8-bit `a+b` bound to a 16-bit return keeps 8 bits and
    `255+255` is 254, not 510). All three spellings measure 510 today.
  * The table named 4 of the **12** shapes that frame. The biggest omission for SV RTL is
    a **2-state return type**: `function int f` frames where `function logic [31:0] f`
    with the identical body inlines.

  * ⚠️⚠️ **And `able` is ANTI-correlated with speed on exactly the body shape the report
    cites.** The closing sentence used to file *"widen the inliner to control-flow bodies"*
    as the improvement. Measured, interleaved, same design, only the body wrapped in
    `if (1'b1) … else …`:

    | body | inlined | framed | winner |
    |---|---|---|---|
    | 6 chained statements, local read **once** each | 0.19 s | 0.24 s | inline 1.27× |
    | …read **twice** each | 1.77 s | 0.31 s | **framed 5.6×** |
    | …read **three times** each | 14.39 s | ~0.35 s | **framed ~40×** |

    Digests are byte-identical in every pair, and `elab_s` stays flat at 0.35 ms across a
    0.16 s → 14.36 s spread of `sim_s` — so the arena SHARES the substituted subtree as a
    DAG and the evaluator re-walks it as a TREE. The inline fold is therefore
    kᶰ in (references per statement)^(chained statements) where the frame path is linear,
    and the shape that blows up — an accumulator re-read inside a chain — is what a
    cryptographic combinational function is made of. Widening the inliner would convert
    the reporting design's 0.31 s into 1.8 s or 14 s at unchanged output.

    ⇒ **`able` is a coverage number, not a speed proxy.** The item filed in ROADMAP §3 is
    now the DAG re-walk (memoise a shared sub-expression per activation), not the inliner.

  So on real RTL `automatic` is rarely the binding constraint: the reporting design has 24
  `function automatic` in its RTL, and removing the keyword from all 24 moved
  `user_call_in_expr` from 262 to 261 — **0.4%** — because 16 of those 24 contain `for` or
  `case`. That observation stands; what changed is what to do about it.

### Documentation

- **Several documents still described the simulator as running on an interpreter.**
  Phase B/D made `native` — a compiled op-stream over a flat arena — the default and
  the only executor a released build contains, but the user manual still said "the
  backend is a deterministic IR-walking interpreter", the CLI reference still listed
  `--backend <interp|vm>` with **"`interp` (default)"**, and three `docs/preview/`
  specs still introduced the backend as `인터프리터 방식 (IR-walking)` in the present
  tense. A reader — human or model — could reasonably conclude vitamin interprets.

  Worst of these, because it is the document an agent reads to interpret vitamin's
  output: **`docs/preview/19-ai-agent-observability.md` claimed `--backend native`
  "still falls back to the VM" and that `"native"` appears only in
  `backend_requested`.** Neither is true — an ordinary run writes `backend: native`,
  `backend_requested: native`, `native.refused: null` — so an agent following that
  spec would read the `backend` field and conclude native had not run.

  All corrected against the running binary. The manual's per-backend speedup table
  was **removed rather than refreshed**: stale numbers are what made the section
  wrong, so it now states the ordering (`native` < `vm` < `interp`) and the commands
  that reproduce it, leaving the numbers in one place. That ordering was re-measured
  for this change on `bench/picorv32` — 18.0 s / 33.9 s / 52.8 s, release, warm — on
  its own default testbench settings, so those figures are not comparable to the
  corpus runner's picorv32 row, which drives a different configuration. The 2026-05 design spec, which predates all of this,
  carries a HISTORICAL banner instead of being rewritten.

### Fixed

- **The constant domain now computes in the width the declaration states, not in i64.**
  Two external reports (round-33 and an AES IP audit) converged on one axis: every
  crypto/AXI constant idiom that mixes a NAME with a wide value was rejected, and which
  operator you wrote decided whether the parameter existed at all. `A ^ 128'h1` folded
  and `A ^ B` — same value, named — did not; `+`, `-`, `*` and the comparisons had no
  wide arm; a select of a >64-bit parameter (`A[127:64]`, `A[127]`) had none either; and
  a reduction (`^A`) or `$countones` had none at ANY width. All of them fold now, and
  every value was measured against **both** iverilog 13.0 and Verilator 5.050.

  The pieces, because they were separate causes:
  - **A NARROW named parameter is now an operand of the wide fold**, read at its
    DECLARED width. The width comes from `param_range` — the map that records only
    declared provenance — and not from `param_meta`, where widths inferred from a value
    also live. That distinction is the whole soundness argument: §4.5.373 built the
    reductions on `param_meta` and measured `localparam W = 4'hF | 4'h0;` reducing 32
    bits where both oracles hold 4, then reverted. With the range declared, the stored
    value IS canonical at that width — measured on the same counterexample.
  - **Wide arithmetic and comparison arms** (`+ - *`, `< <= > >= == != === !==`, `&&`
    `||` `!`), the **reductions** (`& | ^ ~& ~| ~^`), **bit / part / indexed-part
    selects**, the **conditional**, `>>>`, and `$countones` / `$onehot` / `$onehot0` /
    `$signed` / `$unsigned`. Division and modulus stay out.
  - **A package parameter may be wider than 64 bits.** `localparam logic [127:0] K =
    128'he1…;` inside a `package` was `E3009` while the identical declaration in a
    module, in a `#()` header, in a one-element array or inside a packed struct all
    worked — the package's scalar path simply had no fourth domain to fall into. It
    travels through wildcard and explicit imports and through `pkg::K`.
  - **An override carries its WIDTH.** IEEE §6.20.2 gives an untyped parameter the range
    of its FINAL override value, and the i64 channel carried no range, so
    `#(.M_ISSUE(M_ISSUE))` forwarding `{2{32'd4}}` arrived 35 bits wide where every
    other tool has 64 — and the per-port slice `M_ISSUE[32 +: 32]` then read past the
    end. A `-G K=128'h…` override, which could previously only be refused, now applies.
  - **A replication COUNT may be a name.** `{N{32'd2}}` and `parameter [S*32-1:0] MASK =
    {S{…}}` fold. §4.5.371 built this and reverted it over four blocking defects; all
    four are answered by folding the count through the *same* name resolver the
    surrounding fold uses rather than through a second evaluator.
  - **Package `real` reaches module-scope constants.** `localparam real Q = pk::R*2.0;`,
    `int'(pk::R*2.0)`, a `parameter real` port default and `generate if (pk::R > 2.0)`
    were `E3009` while a byte-identical MODULE-LOCAL real folded and the package
    string crossed the same boundary fine.
  - **String methods fold in a constant context.** `localparam int W = S.len();` and the
    `getc` / `compare` / `ato*` family.

- **`generate` / `endgenerate` are optional (IEEE 1800-2017 §27.3), and a `genvar` may be
  declared in the `for` header (§27.4).** `if (…) begin … end` and `for (…) begin … end`
  at module scope are the dominant modern spelling and what synthesis tools are handed;
  vitamin required the wrapper, and the error it produced pointed at the `end`/`else`
  that followed rather than at the missing keyword.

- **A package's STATIC `function` could not call its own sibling under a selective
  import.** `import p::gmul;` made `gmul`'s body's call to `xtime` an
  `E3010 call to undeclared function`, while spelling the same function `automatic`
  worked and so did importing `xtime` as well — which is the caller's business, not the
  callee's. IEEE §26.3 resolves a routine's body in its DECLARING scope; only the frame
  path carried that scope, and the inline path now carries it too (around the BODY only,
  never around the actual arguments, which belong to the caller).

- **A `pkg::`-qualified value may take a method.** `pk::S.len()` was three parse errors
  at one column, none of which contained the words "method", "package" or "::".

### Diagnostics

- **A constant-fold rejection now points at the declaration and names the cause.** The
  caret came from the elaborator's ambient span, which during module elaboration is the
  MODULE HEADER — so every rejection in one module printed the same `file:line:col`, at
  a line holding no parameter, and finding the culprit meant commenting declarations out
  one at a time. And the text stopped at *"value is not a foldable constant
  expression"*, so three declarations rejected for three unrelated reasons (a package
  `real`, a string method, a replication count) were indistinguishable — none of the
  words `real`, `string` or `replication` appeared in any of them, and when the cause
  was an UNDEFINED NAME the name was in hand and thrown away.

- **A missing package file produces one error that names the package, not seven that do
  not.** `function f(input q::mode_e m);` with `q` absent produced seven `E2002`s — the
  first at the `::`, the rest at perfectly correct declarations further down that only
  failed because the port list never closed — and the package's name appeared in none of
  them.

- **An enum method rejection describes enum methods.** `x.name()` on an enum whose label
  names a `parameter` was reported as an *"unsupported hierarchical function call … the
  callee must be a framed function with input-only scalar formals … reached through an
  instance path"*, which describes a different feature entirely, and carried no
  `file:line` at all.

- **A non-constant bound in a declaration is reported once, at the bound.** The range is
  folded by more than one pass, so the same `$clog2(n)` printed twice, both times with
  the caret on the `logic` keyword rather than on the `$clog2`.

- **An unconnected child INPUT warns.** vitamin warned about a dangling `output` and
  `inout` and was silent about a dangling `input` — which is backwards with respect to
  consequence: a dangling output discards a value, a dangling input MANUFACTURES one
  (`z` at time 0) and propagates it. `W-ELAB-FEATURE-LIMIT`, and a ROOT module's own
  ports stay silent as before.

- **A variable with BOTH a declaration initializer and an `always_comb` driver warns.**
  `logic rdy = 1'b1; always_comb rdy = …;` ran at exit 0 with nothing to say, while
  xcelium stops elaboration (`*E,MULAXX`) and Verilator errors (MULTIDRIVEN). Nothing
  about the simulated value changes; this is the warning that was missing.


- **A `real` constant could not reach an integer context, even when you wrote the
  conversion.** `logic [int'(R)-1:0] v;`, `{int'(R){1'b1}}`, `$clog2(R)` in a width, and
  `localparam int M = R*2.0;` were all rejected with `VITA-E3009` — while this manual told
  users to "convert it explicitly with `int'()` or `$rtoi()`", advice that did not work.
  All of them now fold, matching both iverilog and Verilator, at module, `generate` and
  package scope alike. `int'()` rounds half **away from zero** (`int'(-2.5)` is −3) and
  `$rtoi` truncates, per §6.24.1 and §20.10.

  The expression is evaluated **whole in the real domain** and only the converted result
  becomes an integer, so `R/2` is still `1.75` and `generate if (R/2 > 1)` still tests
  `1.75 > 1`. An earlier attempt converted at the leaf instead and silently picked the
  wrong `generate` branch; that is why an IMPLICIT conversion (a bare `R` in a width bound
  or a replication count) stays rejected. It is not a missing feature — the two reference
  tools disagree about those, in opposite directions: iverilog sizes `[R-1:0]` while
  Verilator rejects the design, and for `{R{1'b1}}` iverilog rejects while Verilator
  replicates. With no agreed answer, vitamin asks you to write the conversion.

- **`v[int'(<real param>):0]` selected one bit, silently.** A part-select whose bound was
  an explicitly converted real read a single bit at exit 0 where iverilog reads the whole
  range (`v[int'(3.5):0]` is `v[4:0]`). Same root as the next entry.

- **An unfoldable cast in a declaration bound declared one bit, silently.** `logic
  [int'(NOPE)-1:0] v;` ran at exit 0 with a 1-bit net, while the bare `[NOPE-1:0]` twin was
  already loud about that same undefined name. A bound that cannot be folded is now loud
  whatever node it is written with.

- **`$clog2` of a real literal produced an empty replication.** `{$clog2(8.0){1'b1}}`
  replicated **zero** times at exit 0; both oracles replicate 3.

- **`$bits(<expression>)` used as a packed declaration bound silently declared one bit.**
  `wire [$bits(8'h00)-1:0] c;` produced a 1-bit net, so an 8-bit assignment truncated to
  `1` at exit 0 in every backend — and on a port it truncated across the module boundary.
  The same call already answered 8 at runtime and 8 as an unpacked dimension, so one source
  line had three answers. It now folds for a literal, a concatenation and a replication;
  shapes the constant domain still cannot see are LOUD instead of silently one bit
  (previously even `$bits(<undeclared name>)` declared a 1-bit net). Reported externally.

- **Two rejection diagnostics quoted a restriction that had been removed.** The file-read
  system functions and `$value$plusargs` both said they are "supported only as the direct
  rhs of a blocking assignment", which stopped being true when those calls were opened for
  `if` conditions, `case` scrutinees, nonblocking right-hand sides and more. Following the
  message made a user revert working code. Both now state their actual — and different —
  reasons, and the caret points at the call rather than at the enclosing statement.

- **`a[7:0][3:0]` produced no portability warning** while `(a^b)[3:0]` did, even though the
  same `W2004` text says iverilog rejects every form. iverilog states the rule exactly —
  all but the final index in a chain must be a single value, not a range — so the warning
  now covers it. `mem[i][3:0]`, which is legal everywhere, stays silent.

- **Two diagnostics contradicted each other on one event.** A parameter override wider than
  the 64-bit override channel warned "is not a constant; default kept" while a companion
  check errored — it is a constant, and no default was kept. The wide-literal case is now
  named for what it is; a genuinely non-constant override still reports that its default
  was kept, because there that is true.

### Fixed

- Two doc comments (`sim-engine/src/lib.rs`, `tests/backend_equiv.rs`) still described the
  Stage-B state — "the VM is not yet built, so ALL bodies fall back" — which the dispatch
  in `sched/scan_arm.rs` has contradicted since Stage C landed.

## [0.1.0] — 2026-07-31 · initial release

The first tagged release. Everything below this heading is the development
history that led to it.

**The major version stays at `0` deliberately.** `tool_semver_major` is a hard
staleness gate (`crates/vita-artifact/src/gate.rs`), so a `0 → 1` bump would
invalidate every existing `.velab` / `.vu` artifact — and semver-0 is the honest
signal while [docs/ROADMAP.md](docs/ROADMAP.md) §2/§3 still carry open
correctness items.

Release state: **5009 tests** green on Ubuntu, macOS and RHEL 9 · `format_version`
**26** · MSRV **1.85** · 59 diagnostic codes.

### Fixed

- **A call's copy-out destination was invisible to the classifier.** `Terminator::Call`
  carries only `{target, ret_bb}`; the destinations live in a call-site side table, so a
  statement-level walk over lvalues never saw them. A bare call inside a call frame whose
  `output`/`inout` actual was a module net therefore reached an executor that cannot route
  that write and **panicked with no diagnostic and no source location** (exit 101). Three
  earlier slices had recorded the trigger as "not yet named" and reverted twice, because
  they were looking at statement *position* rather than at the classifier's blind spot.
  Fixing it also turned four neighbouring loud rejections into working support.
- **An unrelated `$display("x")` decided which executor ran a subroutine body.** The
  classifier looked at a blocking assignment's *destination* only, so an effect carried in
  the right-hand side was invisible. Functions shared the same root; a `static task`'s
  `string` local needed a third collector; and `$fatal` could lose to its own `$finish`.
- **A frame-local `string`'s byte writes went to the wrong storage.** `s[i] = c` wrote
  through the dynamic heap while a frame-local string is slab-stored in the frame slot, so
  the write silently vanished. (Pre-existing; surfaced when the loud gate above was lifted.)
- **Eleven further silent-wrongs** found while fixing the round-20 report, including a
  constant fold that was not shadow-aware and a stand-down guard whose scope was a whole
  function and whose key was module-global.

### Changed

- **Runtime array-index and `$readmem*` diagnostics now say WHERE.** `VITA-E4002` /
  `VITA-W4029` (out-of-range / unknown array word index) named the array but not the
  indexing site, and `VITA-W4023` (`$readmem*`, `$writemem*`, `$fread` file trouble) named
  the file but not the call. Both now print `file:line:col … [in instance]` like the
  severity diagnostics, in one-shot and staged runs alike, so one table read from three
  places produces three distinguishable reports instead of N identical lines. Two limits,
  both deliberate: an access inside a `function`/`task` body is anchored at the **calling
  statement** (the compiled backends record it and report it at that statement's boundary,
  and anchoring deeper would make the same design print different lines under different
  `--backend` settings), and an access in a branch condition — evaluated after the last
  statement of its block — stays unanchored rather than borrowing that statement's line.
- `E3009`'s message no longer claims that a bare call statement in that position works —
  that is precisely the form that used to panic. It now names the real boundary, and a
  rejected call terminator is no longer reported as "a timing/suspend/fork control".
- An unroutable frame write is a **runtime fatal naming the net** instead of a panic.
- `--threads` / `-j` help text now says what it is: a waveform-writer budget. Simulation
  is single-threaded, and the flag never affected it.

### Notes on performance

An external report attributed a 4.3× slowdown at combinational depth 6 to vitamin not
levelizing deep combinational cones. Measured against Icarus Verilog with total work held
fixed, **Icarus scales the same or worse** (4.15× vs 3.55× at depth 12) and vitamin's
absolute wall time is 0.80–0.99× of it. The depth cost is a property of interpreted
event-driven delta cycles, not a defect; the gap to a compiled, compile-time-levelizing
simulator is a separate axis, analysed in
[docs/preview/18-acceleration-analysis.md](docs/preview/18-acceleration-analysis.md).

## [2026-07-29 · round-19/20]

### Fixed

- **A call that RETURNS A VALUE now counts as writing its `output` actual.** The
  definite-assignment walk recognized that write only where a call can stand as a
  *statement* — a bare enable, or a whole `if`/`while` condition. The moment the call
  returns a value it can sit anywhere an expression can, and there the walk asked only
  "does this mention the name?", for which a mention is always a read. So
  `go = nxt(5, r);`, `if (nxt(5, r) == 1)` and `while (n < lim && rsp_next(fd, r) == 1)`
  — the standard table-driven `.rsp` / CAVP vector walker — were all rejected. That was
  33 of the 34 diagnostics in the round-19 report, and the whole of its `TB=sha2`
  regression.
- **A branch knows what its condition evaluated to.** `a && f(out r)` is true only when
  BOTH operands ran, so the loop body / `then` branch knows `r` is written even though
  the loop exit does not; `a || f(out r)` is false only when both ran, which is what an
  `else` branch gets. (Verified against iverilog 13 with an observable side effect in
  place of the copy-out.)
- **`void'(f(…, out r));` and the bare `f(…, out r);` statement now lower.** Discarding
  the return value is the natural way to make an out-formal call a statement — and it
  was rejected, which left a testbench no way to express the write at all. Statement
  position is in fact the easiest case: the return slot goes to a throwaway temp and the
  copy-out (including an `inout`'s copy-in) happens. The "supported positions" message
  had also gone stale by omitting statement position; it now lists it.
- **A named argument no longer ends the definite-assignment walk.** The call resolvers
  bailed on the first `.formal(v)` they saw, so a call that uses one precisely to leave
  the other defaults alone read as unanalysable and the walk blamed a local several
  arguments to its left. Positional-then-named mapping (IEEE 1800 §13.5.4) is now
  applied. Building it exposed that the output/inout-formal function path never
  performed the named-argument reorder at all, and produced two diagnostics naming
  neither cause.
- **SILENT-WRONG: a default argument value was evaluated in the CALLER's scope.**
  IEEE 1800 §13.5.4 evaluates it where the subroutine is declared. A caller that
  declared its own `g` therefore hijacked a callee default that names `g`: vita printed
  `91` where iverilog prints `6`, at exit 0 with no diagnostic. The same hazard for a
  class method's default was already closed; the plain function/task twin was not. The
  guard compares BINDINGS rather than banning names, so a default naming a module net
  still resolves — from a module process and from a generate block alike.
- **SILENT-WRONG: file reads inside a framed subroutine body returned 0.** `$fgets`,
  `$fscanf`, `$sscanf`, `$fread`, `$fgetc` and `$ungetc` do their real work as a
  statement-level effect that only the process executor performs; a frame body ran the
  same expression through the pure evaluator, which returns X and touches nothing. So
  `rc = $fgets(line, fd);` inside a `function automatic` yielded `rc=0` and an empty
  string where iverilog reads the line — exactly the walker shape the fix above just
  made reachable. It is now a runtime fatal. (An elaborate-time gate was tried and
  measured wrong: a `task automatic` is lowered both framed and inline, and the inline
  copy — the one its callers run — reads the file correctly.)


- **A callee that advances time no longer ends the caller's definite-assignment
  scan.** The deep (callee-body) reference walker had no arm for `@(posedge clk)`,
  `#1`, `wait`, or `wait fork`, and a `_ => false` in a walker keyed on a name means
  "may reference ANY name". One timing control anywhere in a task therefore made every
  block-local declared after a call to it unusable — which is the standard clocked
  driver (`preload()`, `run_scenario()`), and was 11 of the 12 diagnostics in the
  round-18 report. The same mistake had been fixed in the shallow twin a round earlier.
- **SILENT-WRONG: a shared flattened net plus a call that suspends.** Two same-named
  block-locals share one net; one block writes it, calls a one-line helper that does
  `@(posedge clk)`, and reads back — observing the sibling block's write. vita printed
  `A v=99` where iverilog prints `A v=1`, at exit 0, identically at `c8ad2b4` and
  `46b9816`. The shared-net rule read only *syntactic* timing, so a wrapper hid the
  suspend; and the top-level walk returned early once the local was assigned, so the
  rule was never consulted at all. Both are closed.
- **A struct member write that covers the whole variable is a whole write.**
  `rm.c = 5;` on a single-member struct left the walk believing `rm` was unwritten.
  Members are constant part-selects after the parser's desugar, so the rule is bit
  coverage — which also accepts field-by-field writes and hand-written
  `x[31:16] = a; x[15:0] = b;`. Partial coverage stays loud.
- **`automatic` is no longer silently dropped from an unpacked-struct block-local.**
  `automatic rec_t r;` could not be resolved by the automatic-lifetime parse helper
  (an unpacked struct is not in the typedef table), so the member fan-out parsed it
  with no lifetime at all and the declaration became static. Two same-named struct
  locals in disjoint blocks then shared one net, while the identical `automatic int`,
  enum, and typedef-alias forms each got their own scope.
- **The first block declaring a shared name is now asked the same question as the
  rest.** The coalesce guard keys on the net already existing, so it only ever saw the
  second and later declarations — an ordering artefact, not a semantic distinction.
  The decision is now a pure AST pre-pass.
- **A call actual naming an unpacked-struct record is seen as touching its member
  nets.** The SoA fan-out renames the variable but not the call arguments, so a write
  through a formal was invisible (a false-loud) and an `inout` copy-in read was too.

### Added

- **`-v` now prints what actually ran.** Driven from a Makefile or a wrapper
  script, the arguments you read and the arguments the process received are
  different texts: the shell has already substituted `$(WIDTH)`, the filelist
  expander has spliced `-f` frames away, and `VITA_THREADS` never appears in the
  command line at all. `-v` prints the resolved form as a block at the top of the
  transcript — the invocation (shell-quoted, paste-able), cwd, every filelist
  opened, the sources actually compiled, incdirs, defines, runtime plusargs,
  output/log paths, elaboration roots and libraries, timeout, and the thread count
  *with its provenance* (`--threads`, `VITA_THREADS`, or `auto`). Empty rows are
  omitted, long lists wrap at the value column, and a flag never wraps away from
  its value. Because it goes through the normal progress stream, `-l/--log`
  captures it in the same file and the same order as the diagnostics it explains.
  Every applet echoes its own stage. Pure reporting: nothing about the run changes
  and nothing is hashed into an artifact.

### Fixed

- **A flag's value inside a filelist is no longer treated as a source path.** The
  expander's list of value-taking flags had not been updated since the original
  five, so every flag added later had its value rewritten against the frame's base
  directory inside a `-F` filelist: `--top top` became `--top /abs/ip/top` and the
  run died with "top module not found", while `--hier-tree h.txt` silently wrote
  `ip/h.txt` instead of the path the caller named. Affected `--top`, `-L`,
  `--work`, `--workdir`, `--upstream`, `--obs-dir`, `--hier-tree`, `--inst-paths`,
  `--probe` and `--probe-file`. Source positionals still resolve, which is the
  whole point of `-F`.

- **A chained method call no longer ends the definite-assignment scan.** The
  expression walker had no arm for `s.substr(a, b).atoi()` (IEEE §8.13 chaining),
  so it answered "may reference" for *every* name — one chain anywhere in a block
  rejected the chain's own assignment target and every local declared after it. It
  also blamed the wrong file: a chain inside a callee body was reported against a
  local in the caller.
- **The definite-assignment walk no longer forgets that a local is already
  written.** Its catch-all rejected any unmodelled statement outright, even on a
  path where the local was definitely assigned. Once written this execution the
  per-entry reset it would have observed is already overwritten, and nothing
  un-assigns it. This is why a dummy write *before* a loop cleared the diagnostic
  while the same write *inside* the loop did not.
- **A timing-controlled first write is supported.** `#1 x = 7;`,
  `@(posedge clk) x = 7;`, `x = #1 7;`, `#1 begin x = 7; end` and
  `wait (c) x = 7;` are blocking writes — the process does not continue until the
  write has happened. A timing prefix that reads the local is still a genuine
  read-before-write and stays loud, and on a *shared* flattened net any
  time-advancing statement stays loud (the scheduler can hand the one net to the
  other block in between).
- **A local that is never written is accepted.** `automatic byte exp[];` passed
  to an `input` formal is not a read-before-write — there is no first write for the
  read to be before. With no writer the flattened static net holds the type default
  at every entry, which is exactly what `automatic` supplies. Proving "no writer"
  consults the callee resolver, so a task that pokes the flattened net through a
  hierarchical self-path still counts as one.
- **SILENT-WRONG: a method call was not seen as a read of its receiver.** The
  shared reference walker checked a call's arguments but not its path head, so
  `s.atoi()` did not count as reading `s`. The block-local scope-leak detector is
  built on that walker: a block-local referenced outside its block only through a
  method call went undetected, coalesced onto the outer binding's net, and the
  outside read returned the block's value (vita printed `1234` where iverilog
  prints `9999`).
- **SILENT-WRONG: `atoi`/`atohex`/`atooct`/`atobin` parsed like `strtol`.** They
  skipped leading whitespace, honored a sign, and stopped at an underscore. IEEE
  1800 §6.16.9 says the conversion "scans all leading digits and underscore
  characters (`_`) and stops as soon as it encounters any other character" — so
  `" 3".atoi()` is 0 (not 3), `"-7".atoi()` is 0 (not -7) and `"1_0".atoi()` is 10
  (not 1). Verified byte-identical to iverilog 13 over 17 inputs. The old code
  carried a comment asserting iverilog's stricter reading was "its bug".
- **SILENT-WRONG: a hierarchical reference could reach an `automatic` block-local.**
  IEEE 1800 §23.9 forbids naming an automatic variable hierarchically — it has no
  static address — but v1's flatten publishes one as a module net, so `tb.a = 99`
  from another module silently wrote per-entry storage. Now rejected on read,
  write and select-write, as iverilog rejects it.

### Added

- **`note:` telling you where the definite-assignment walk stopped.** E3009's
  lifetime message names two possible causes; the third — "the analyzer stopped
  here" — was the real one for most sites and was invisible, because only the
  declaration's location was printed. The note carries the construct's own
  file:line:col and one of six reasons.
- The block-local scope-leak diagnostic now has a location at all: the error
  points at the declaration, a note at the reference that makes it illegal. The
  deferred hierarchical read/write/select-write passes likewise carry the
  originating statement's span, so every diagnostic they raise is locatable.

## [2026-07-29 · round-16] 

### Fixed
- **Definite-assignment for `automatic` block-locals now understands control
  flow.** A `break`/`continue` placed before the local's first write no longer
  reads as a live path arriving at a later read unwritten — every path that
  reaches that read has already executed the write. `if`/`else` and `case` arms
  that jump drop out of the merge the standard way. A real `disable` is
  deliberately *not* treated as a jump: it may name a block that is not an
  ancestor, so the statement runs on.
- **A statement-position call no longer ends the definite-assignment scan.**
  Calls are now proven harmless instead of assumed harmful: the callee's body is
  walked (transitively, on a depth budget) for any reference to the name,
  including hierarchical self-paths such as `t.a`. A callee that can reach the
  name still makes the call a read.
- **Fixed-size unpacked arrays declared `automatic` in a block.** A `'{…}`
  declaration initializer is supported (it re-runs on each block entry, matching
  the dynamic-dimension form), and an array filled element-by-element with
  literal indices is accepted once every declared index has been written.
- **The same name reused at two nesting levels of sibling block trees.** The
  net-creation and body-lowering phases nested their per-block scopes
  differently, so with both levels scoped the nets were created under one path
  and resolved under another. They agree at any depth now.
- **A comma declaration is treated as independent declarators.** Previously a
  collision on the first name rejected all of them — with a message naming a net
  that did not exist — and dropped the whole declaration, so every later use
  reported "undeclared net/variable" one line below its own declaration.
- **`q.pop_front();` / `void'(q.pop_front());` on a queue of structs** whose
  member width comes from a named parameter. Such a queue is stored per field,
  and the per-field fan-out had no discarding-pop case.
- **`return f(arr);` where `f` takes a dynamic-array formal**, and the same call
  buried in a concatenation.

### Changed
- Diagnostics: the hierarchical-task-call rejection now carries
  `file:line:col`; the dynamic-array-formal message no longer states a
  "module-process level" restriction that no longer exists, and names the actual
  reason instead; the same-name block-local message no longer infers the other
  declaration's lifetime.

## [2026-07-17]

### Changed
- `format_version` 21 → 22: IEEE **two-stage `#delay` conversion** — in
  mixed-precision designs a delay is now rounded to the declaring module's own
  `` `timescale `` precision first, then converted to the global simulation
  precision (iverilog-verified). The artifact timescale trailers are extended
  accordingly. (The full per-version history lives in the comments of
  `crates/vita-artifact/src/header.rs`.)

### Fixed
- `**` (power): exponent no longer truncated at narrow result widths.
- Conversion of >64-bit **signed** values to `real`.
- Overflow panic on package-enum label ranges.
- u32 overflow panic in indexed part-selects.
- `W-FLIST-OVERRIDE` now flows through the diagnostic gate, so `-Werror=` and
  `-Wno-` apply to it.

### Added
- FST output: case-normalization hardening of the `.fst` extension dispatch.
- The dev-only `separate-bins` Cargo feature now really builds standalone
  `vcmp`/`velab`/`vrun` binaries (thin shims sharing the multicall path).

## [Phase-1 MVP]

vitamin's first milestone: a working, deterministic, 3-OS-reproducible RTL
simulator for the Verilog-2005 synthesizable subset plus a synthesizable
SystemVerilog subset. The full `preprocess → lex → parse → elaborate → sim-ir →
sim-engine → VCD` pipeline drives both the one-shot `vita` flow and the staged
`vcmp → velab → vrun` flow.

### Language & front-end
- Verilog-2005 synthesizable RTL: modules, ANSI/non-ANSI ports, parameters/
  localparam, `generate`/`genvar`, functions/tasks, hierarchy & instances.
- SystemVerilog subset: `logic`, `always_ff`/`always_comb`/`always_latch`, and the
  user-defined types **enum**, **typedef**, and **packed struct**.
- Multi-dimensional **packed** and **unpacked** arrays.
- Full operator precedence; `casez`/`casex`; `fork`/`join`/`join_any`/`join_none`;
  `#delay`, `@event`, `wait`.
- `` `timescale `` (doc-08 model): unit/precision scaling of `#delay`, `$time`,
  `$realtime`.

### Engine & output
- Event-driven IEEE-1364 scheduler (Active / Inactive / NBA regions), 4-state values.
- Word-parallel (u64) 4-state bitwise & reduction evaluation.
- Hierarchical VCD output with real signal names and module scopes.
- `$display`/`$write`/`$monitor`/`$strobe`; `$dumpfile`/`$dumpvars`/`$dumpon`/
  `$dumpoff`/`$dumpall`; `$finish`/`$stop`; `$time`/`$realtime`; real support
  (`$rtoi`/`$itor`/`$realtobits`/`$bitstoreal`).

### Determinism & artifacts
- SchemaHash-frozen `sim-ir` golden root → 3-OS byte-identical output.
- Staged artifacts (`.vu` / `.velab`) with `format_version` staleness gating.
- Stable diagnostic codes (`VITA-Exxxx` / `VITA-Wxxxx`), doc-15 bijection.

### Verification
- 419 workspace tests; differential harness against Icarus Verilog (`iverilog` +
  `vvp`) for representative designs (skips gracefully when not installed).

### Internal artifact-format history
- `format_version` 1 → 2: staged artifact re-rooted at `SimIr` (M3 IR-backbone freeze).
- `format_version` 2 → 3: `real` (f64) type evolution.

### Known limitations
See [docs/manual/006_limitations.md](docs/manual/006_limitations.md). In brief:
arithmetic lane is 128-bit unsigned / 64-bit signed (wider poisons to X, fail-safe);
`casez`/`casex` treat scrutinee-x as don't-care; `$dumpvars(depth,scope)` args are
ignored (full dump); VCD memory dump is word-0 only; `%t` lacks default field width.

### Platforms
Linux and macOS (CI: Ubuntu, macOS, RHEL9). Windows is not currently supported.
