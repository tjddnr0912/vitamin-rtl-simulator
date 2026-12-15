// review2 probe: IEEE 1800-2017 23.8 upward name reference by MODULE name: `mid.y` in leaf names the
// enclosing instance of module mid (top.u). Legal ; round c's F2-2 (b) rule reads a non-root Definition as no scope.
module leaf; initial #1 $display("r=%0d", mid.y); endmodule
module mid; int y = 5; leaf l (); endmodule
module top; mid u (); endmodule
