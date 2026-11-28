`timescale 1ns/1ns

module v5_two_level_tb;
  reg clk = 1'b0;
  reg [1:0] din = 2'b00;
  wire [1:0] dout;
  integer edge_count = 0;
  integer sample_tick = 0;

  v5_top dut (.clk(clk), .din(din), .dout(dout));

  always #1 clk = ~clk;

  always @(posedge clk) begin
    sample_tick = edge_count * 2;
    $strobe("%0d dout=%b", sample_tick, dout);
    edge_count = edge_count + 1;
  end

  always @(negedge clk) begin
    case (edge_count)
      1: din = 2'b01;
      2: din = 2'b10;
      3: din = 2'b11;
      4: din = 2'b10;
      5: din = 2'b01;
      6: din = 2'b00;
      7: din = 2'b11;
      8: din = 2'b01;
      9: din = 2'b10;
      default: din = 2'b00;
    endcase
  end

  initial begin
    repeat (10) @(posedge clk);
    #1 $finish(0);
  end
endmodule
