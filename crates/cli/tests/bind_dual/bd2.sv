// B1a owed cell bd2 (PB40, R2 BeforeDecl at GUARD-ROOT, B01Hoist hoist.rs:454): a string block-local colliding with an
// outer string of its spelling ; a SIBLING decl's initializer uses `s` BEFORE the block's own declaration of `s`
// (6.21: "A variable declaration shall precede any simple reference" ; the use is the one row after it on the chain).
module top;
  initial begin
    begin
      string s;
      s = "xyz";
      begin
        automatic int n = s.len();
        string s;
        s = "ab";
        $display("bd2 inner n=%0d s=%s", n, s);
      end
      $display("bd2 outer s=%s", s);
    end
    #1 $finish;
  end
  initial #50 begin $display("bd2 TIMEOUT"); $finish; end
endmodule
