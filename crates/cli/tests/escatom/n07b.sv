// F1/F2 is_pkg_scoped contains("::") (rtn.rs:66): a MODULE static task whose escaped name holds `::`, no package of that name
module top;
  int c = 0;
  task \a::b (input int k); c = c + k; endtask
  initial begin #1 \a::b (3); \a::b (4); $display("c=%0d", c); end
endmodule
