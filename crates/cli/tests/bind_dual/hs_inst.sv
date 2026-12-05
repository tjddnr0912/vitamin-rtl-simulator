// B1G4 hs_inst: the twin of hs_mod with the INSTANCE name as the head (IEEE 23.8 b): u found in the parent top -> top.u.o).
// Expected: hs_inst bo=7 then hs_inst mo=3.
module leaf;
  int o = 1;
  initial begin : b
    int o;
    o = 7;
    u.o = 3;
    #1 $display("hs_inst bo=%0d", o);
  end
  initial #2 $display("hs_inst mo=%0d", o);
endmodule
module top; leaf u(); initial #5 $finish; endmodule
