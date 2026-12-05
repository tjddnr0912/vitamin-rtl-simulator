// review1 N2 probe: one package routine reached by two scoped calls from two lowering scopes (module initial, and a module
// function's body). inject_pkg_callees births p::h (KeepExisting, origin Pkg) at each call with at = lex.cur.
package p;
  function automatic int h(input int x); return x + 1; endfunction
  function automatic int g(input int x); return h(x) * 2; endfunction
endpackage
module top;
  int a, b;
  function automatic int w(input int x); return p::g(x) + 100; endfunction
  initial begin
    a = p::g(1);
    b = w(2);
    #1 $display("a=%0d b=%0d", a, b);
  end
endmodule
