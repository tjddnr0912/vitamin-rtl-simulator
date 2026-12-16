// plan4 gc1 (M2 rule R2(b)): an escaped generate label `\g` declares f (Gen key text `\g[0]$f`) and the module declares a function
// whose escaped name is `\g[0]$f` (Bound key text `\g[0]$f`) — one routine-key text, two origins in one window.
module top;
  function int \g+[0]$f (input int k); return k + 1; endfunction
  if (1) begin : \g+ 
    function int f (input int k); return k + 100; endfunction
    initial #1 $display("in=%0d", f(1));
  end
  initial #2 $display("out=%0d", \g+[0]$f (1));
  initial #100 $finish;
endmodule
