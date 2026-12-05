class C;
  int p = 5;
  function int m();
    int r;
    begin
      int q;
      q = 7;
      r = q;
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
    $display("w4q m=%0d", res);
    #1 $finish;
  end
  initial #50 begin $display("w4q TIMEOUT"); $finish; end
endmodule
