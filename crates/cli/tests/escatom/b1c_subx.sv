// EA1 round c, agy F2-2 (b): `sub.x` in top: `sub` is no instance or scope name there (IEEE 1800-2017 23.6) and no module
// of an instance top sits in (23.8's upward name by module_identifier: top is a root) ; the Hier question left EA1 (R-EA28).
module sub; int x = 1; endmodule
module top;
  sub u ();
  initial #1 $display("r=%0d", sub.x);
endmodule
