// plan5 c06 (N1, Q-B <-> lookup_net_scoped, UP through TWO instances, relative name): a grandchild reads `\a .b.x` upward (Q-B) ;
// top writes and reads through lookup_net_scoped.
module gchild;
  initial #2 $display("c=%0d", \a+ .b.x);
endmodule
module child;
  gchild v ();
endmodule
module top;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  child u ();
  initial begin \a+ .b.x = 5; #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  initial #10 $finish;
endmodule
