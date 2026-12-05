// premise4 p07x (D10 / TW-W): p07w + a hierarchical WRITE through `\a .b.x` (lookup_net_scoped misses -> defer_hier_write -> Q-B),
// so EA3's Q-B flip moves which net the write lands on: a VCD VALUE move, not a read-only stdout move.
module top;
  if (1) begin : \a 
    if (1) begin : b
      int x = 1;
    end
  end
  if (1) begin : \a.b 
    int x = 2;
  end
  initial begin $dumpfile("w.vcd"); $dumpvars(0, top); end
  initial begin #1 \a .b.x = 5; #1 $display("p=%0d q=%0d", \a .b.x, \a.b .x); end
  initial #10 $finish;
endmodule
