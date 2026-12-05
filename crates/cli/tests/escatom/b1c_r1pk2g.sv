// review1 N2 probe variant: the second scoped call sits in a named generate block (lowered at cur = top.g[0]).
package p;
  function automatic int h(input int x); return x + 1; endfunction
  function automatic int g(input int x); return h(x) * 2; endfunction
endpackage
module top;
  int a, b;
  initial a = p::g(1);
  if (1) begin : g
    initial b = p::g(2);
  end
  initial #1 $display("a=%0d b=%0d", a, b);
endmodule
