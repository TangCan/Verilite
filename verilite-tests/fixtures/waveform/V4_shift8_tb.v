`timescale 1ns/1ns

module v4_shift8_tb;
  reg clk = 1'b0;
  reg rst = 1'b0;
  reg din = 1'b1;
  wire [7:0] q;
  integer edge_count = 0;
  integer sample_tick = 0;

  v4_shift8 dut (.clk(clk), .rst(rst), .din(din), .q(q));

  always #1 clk = ~clk;

  always @(posedge clk) begin
    sample_tick = edge_count * 2;
    $strobe("%0d q=%b", sample_tick, q);
    edge_count = edge_count + 1;
  end

  always @(negedge clk) begin
    case (edge_count)
      1: din = 0;
      2: din = 1;
      3: din = 1;
      4: din = 0;
      5: din = 1;
      6: din = 0;
      7: din = 0;
      8: din = 1;
      9: din = 1;
      default: din = 1;
    endcase
  end

  initial begin
    repeat (10) @(posedge clk);
    #1 $finish(0);
  end
endmodule
