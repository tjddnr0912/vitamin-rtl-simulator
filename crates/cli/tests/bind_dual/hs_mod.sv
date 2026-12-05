// B1G4 hs_mod: hier_path_is_self's head is the MODULE name (IEEE 23.8 module_identifier.item_name) ; a block-local of the same spelling.
// IEEE: leaf.o is leaf's module variable o ; inside b, bare o is b's o. Expected: hs_mod bo=7 then hs_mod mo=3.
module leaf;
  int o = 1;
  initial begin : b
    int o;
    o = 7;
    leaf.o = 3;
    #1 $display("hs_mod bo=%0d", o);
  end
  initial #2 $display("hs_mod mo=%0d", o);
endmodule
module top; leaf u(); initial #5 $finish; endmodule
