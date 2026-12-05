// EA1 round c, agy F2-4 variant: `import p::g;` at the module and `p::g()` called scoped inside a generate block.
package p;
  function int h(int x); return x + 1; endfunction
  function int g(int x); return h(x); endfunction
endpackage
module top;
  import p::g;
  initial #1 $display("a=%0d", g(1));
  if (1) begin : g1
    initial #2 $display("b=%0d", p::g(2));
  end
endmodule
