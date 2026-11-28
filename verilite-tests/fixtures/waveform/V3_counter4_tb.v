`timescale 1ns/1ns

module v3_counter4_tb;
  reg clk = 1'b0;
  wire [3:0] q;
  integer edge_count = 0;
  integer sample_tick = 0;

  v3_counter4 dut (.clk(clk), .q(q));

  always #1 clk = ~clk;

  always @(posedge clk) begin
    sample_tick = edge_count * 2;
    $strobe("%0d q=%b", sample_tick, q);
    edge_count = edge_count + 1;
  end

  initial begin
    repeat (16) @(posedge clk);
    #1 $finish(0);
  end
endmodule
