// premise4 gc2 (A5 / R1-R2 totality): generate `\a.b` and generate `b` each declare f. gen_rtn_key (elab.rs:76-92) keeps only segments
// holding `[`, so `\a.b[0]` contributes `b[0]` and BOTH births form the Gen key `b[0]$f`: one text, two births, the SAME origin (Gen).
module top;
  if (1) begin : \a.b 
    function int f (input int k); return k + 100; endfunction
    initial #1 $display("ab=%0d", f(1));
  end
  if (1) begin : b
    function int f (input int k); return k + 1; endfunction
    initial #2 $display("b=%0d", f(1));
  end
  initial #100 $finish;
endmodule
