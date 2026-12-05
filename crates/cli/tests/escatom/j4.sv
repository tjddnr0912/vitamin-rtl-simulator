// premise2 j4: $dumpvars(0, \a .b) — a scope argument whose path joins an escaped piece and a plain piece — with a net z OUTSIDE it.
// elaborate encodes the argument into a SimIr string const `fq\x01raw` (systask.rs:683-687) ; the engine matches it against the net
// name sidecar (queues_io.rs:616-623) and dumps EVERYTHING when no candidate matches (queues_io.rs:644-646).
module top;
  int z = 7;
  if (1) begin : \a 
    if (1) begin : b
      int y = 2;
    end
  end
  initial begin $dumpfile("w.vcd"); $dumpvars(0, \a .b); #1 $display("y=%0d z=%0d", \a .b.y, z); end
endmodule
