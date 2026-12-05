// B1a root-block cell (B01Hoist, a01 hoist.rs:446): the gate runs for a string block-local that
// COLLIDES with an existing net (the middle `s`), over its block's statements — which hold a nested
// block redeclaring `s` (the per-statement record's ROOT declares the asked spelling).
module top;
  initial begin
    begin
      string s;
      s = "out";
      begin
        string s;
        s = "mid";
        begin
          string s;
          s = "in";
          $display("rb_str inner s=%s", s);
        end
        $display("rb_str middle s=%s", s);
      end
      $display("rb_str outer s=%s", s);
    end
    #1 $finish;
  end
  initial #50 begin $display("rb_str TIMEOUT"); $finish; end
endmodule
