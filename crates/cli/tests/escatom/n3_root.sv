// b9-nb-plan1 U1 cell n3_root (addendum A4): a `$root.` reference names the root instance (IEEE 1800-2017 23.6).
module leaf; initial #1 $display("r=%0d", $root.top.x); endmodule
module top; int x = 7; leaf l (); endmodule
