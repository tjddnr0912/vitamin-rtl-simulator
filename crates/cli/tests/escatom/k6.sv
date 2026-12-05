// an explicitly imported package function whose body reads a package variable the module shadows (rtn_pkg side map, package.rs:2029-2143)
package p;
  int X = 5;
  function int f(input int a); return X + a; endfunction
endpackage
module top;
  int X = 9;
  import p::f;
  int r;
  initial begin #1 r = f(1); $display("r=%0d", r); end
endmodule
