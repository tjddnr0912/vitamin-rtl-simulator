// plan5 c13 (N1, Q-F pair, F3-3 stable_type_key structs/mod.rs:184-196): a struct member typed by the ONE-atom name `\s::u` (p's,
// 8 bits, via the wildcard import) beside package \s's u (4 bits). IEEE: outer_t = 8 + 2 = 10 bits.
package \s ;
  typedef struct packed { logic [3:0] f; } u;
endpackage
package p;
  typedef struct packed { logic [7:0] f; } \s::u ;
endpackage
module top;
  import p::*;
  typedef struct packed { \s::u  m; logic [1:0] k; } outer_t;
  outer_t o;
  initial begin o = '0; o.m.f = '1; #1 $display("w=%0d o=%0h", $bits(outer_t), o); end
  initial #10 $finish;
endmodule
