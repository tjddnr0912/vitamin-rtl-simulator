// plan5 c12 (N1, Q-F pair, F3-3 copy_wildcard_slots type_rec.rs:384): package p declares a type named by ONE escaped atom `\q::t` ;
// package \q declares t. A wildcard import of p binds `\q::t` (one atom, 8 bits) ; `\q ::t` (package \q, type t) is 4 bits.
package \q ;
  typedef logic [3:0] t;
endpackage
package p;
  typedef logic [7:0] \q::t ;
endpackage
module top;
  import p::*;
  \q::t  a;
  \q ::t b;
  initial begin a = '1; b = '1; #1 $display("a=%0d b=%0d", $bits(a), $bits(b)); end
  initial #10 $finish;
endmodule
