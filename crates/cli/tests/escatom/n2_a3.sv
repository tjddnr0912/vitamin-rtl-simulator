// b9-nb-plan1 U1 cell n2_a3 (agy F3-1 / addendum A3): IEEE 1800-2017 23.8 b) -- an upward search does not stop at mid's `u`
// (an s1, no item b) ; it goes on to top's `u` (an s2) and reads b = 2. Needs each instance's definition and path[1..].
module s1; int a = 1; endmodule
module s2; int b = 2; endmodule
module leaf; initial #1 $display("r=%0d", u.b); endmodule
module mid; s1 u (); leaf l (); endmodule
module top; s2 u (); mid m (); endmodule
