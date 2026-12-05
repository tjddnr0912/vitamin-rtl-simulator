// B1a root-block cell (B10DynRo inline_fn.rs:984): a function with an input dynamic-array formal whose
// body holds a block redeclaring the formal's spelling.
module top;
  function automatic int g(input int q[]);
    int s;
    s = q[0];
    begin
      int q;
      q = 7;
      s = s + q;
    end
    return s;
  endfunction
  int d[];
  initial begin
    d = new[2];
    d[0] = 5;
    d[1] = 6;
    $display("rb_dyn g=%0d", g(d));
    #1 $finish;
  end
  initial #50 begin $display("rb_dyn TIMEOUT"); $finish; end
endmodule
