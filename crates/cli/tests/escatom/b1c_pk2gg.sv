// EA1 round c, agy F2-4 / review N2: one package routine g (calling its sibling h) called scoped from two generate blocks of
// one module: inject_pkg_callees births p::h at two scope nodes (top.g1[0], top.g2[0]).
package p;
  function int h(int x); return x + 1; endfunction
  function int g(int x); return h(x); endfunction
endpackage
module top;
  if (1) begin : g1
    initial #1 $display("a=%0d", p::g(1));
  end
  if (1) begin : g2
    initial #2 $display("b=%0d", p::g(2));
  end
endmodule
