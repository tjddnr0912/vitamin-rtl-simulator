// plan5 c09 (N1, Q-B <-> lookup_net_scoped, DOWN through an INTERFACE PORT): the interface body writes through lookup_net_scoped ;
// rd reads `p.\a .b.x` through its port (lookup_net_scoped on the port's alias texts) ; top reads `i.\a .b.x` (instance path).
interface ifc;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  initial begin \a+ .b.x = 5; #1 $display("i=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
endinterface
module rd(ifc p);
  initial #2 $display("r=%0d", p.\a+ .b.x);
endmodule
module top;
  ifc i ();
  rd r (.p(i));
  initial #3 $display("t=%0d", i.\a+ .b.x);
  initial #10 $finish;
endmodule
