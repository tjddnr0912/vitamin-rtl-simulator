// plan3 Q3 witness (B01Hoist, X01): a string block-local colliding with an outer scalar of its spelling ; its SIBLING decl's
// initializer holds a with-iterator spelled like it (7.12: the iterator's scope is the with expression) — the string is never read
module top;
  int q[$];
  initial begin
    q = '{1, 2, 3};
    begin
      int s;
      s = 4;
      begin
        string s;
        automatic int n = q.sum(s) with (s + 1);
        $display("w_hs inner n=%0d", n);
      end
      $display("w_hs outer s=%0d", s);
    end
    #1 $finish;
  end
  initial #50 begin $display("w_hs TIMEOUT"); $finish; end
endmodule
