class C;
  int p = 5;
  function int m();
    int r;
    begin
      int p;
      p = 7;
      r = p;
    end
    return r * 10 + p;
  endfunction
endclass
module top;
  C c;
  int res;
  initial begin
    c = new;
    res = c.m();
    $display("w4b m=%0d", res);
    #1 $finish;
  end
endmodule
