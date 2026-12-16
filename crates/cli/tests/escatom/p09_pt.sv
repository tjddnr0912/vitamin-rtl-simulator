// an escaped instance named \a[1] beside element 1 of the instance array \a: the flat text `\a[1]` names both (IEEE 23.6 instance select)
module leaf #(parameter int V = 0); int x = V; endmodule
module top;
  leaf #(1) \a+  [0:1] ();
  leaf #(2) \a+[1]  ();
  initial #1 $display("p=%0d q=%0d", \a+ [1].x, \a+[1] .x);
endmodule
