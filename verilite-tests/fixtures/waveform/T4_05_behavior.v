module verilite_bram_stub #(
    parameter DEPTH = 1,
    parameter WIDTH = 1,
    parameter ADDR_WIDTH = 1
)(
    input clk,
    input we,
    input [ADDR_WIDTH-1:0] waddr,
    input [WIDTH-1:0] wdata,
    input [ADDR_WIDTH-1:0] raddr,
    output [WIDTH-1:0] q
);
    reg [WIDTH-1:0] mem [0:DEPTH-1];
    always @(posedge clk) begin
        if (we && waddr < DEPTH) begin
            mem[waddr] <= wdata;
        end
    end
    assign q = (raddr < DEPTH) ? mem[raddr] : {WIDTH{1'bx}};
endmodule

module verilite_dsp_stub #(
    parameter WIDTH = 1
)(
    input [WIDTH-1:0] a,
    input [WIDTH-1:0] b,
    input [WIDTH-1:0] c,
    output [WIDTH-1:0] result
);
    assign result = a * b + c;
endmodule

module t405_behavior(
    input [0:0] clock_in,
    input [0:0] we,
    input [1:0] waddr,
    input [3:0] wdata,
    input [1:0] raddr,
    input [3:0] a,
    input [3:0] b,
    input [3:0] c,
    output [3:0] q,
    output [3:0] result
);
  wire [0:0] verilite_n8_p0;
  wire [0:0] verilite_n8_p1;
  wire [1:0] verilite_n8_p2;
  wire [3:0] verilite_n8_p3;
  wire [1:0] verilite_n8_p4;
  wire [3:0] verilite_n8_p5;
  wire [3:0] verilite_n9_p0;
  wire [3:0] verilite_n9_p1;
  wire [3:0] verilite_n9_p2;
  wire [3:0] verilite_n9_p3;
  verilite_bram_stub #(.DEPTH(4), .WIDTH(4), .ADDR_WIDTH(2)) memory (.clk(verilite_n8_p0), .we(verilite_n8_p1), .waddr(verilite_n8_p2), .wdata(verilite_n8_p3), .raddr(verilite_n8_p4), .q(verilite_n8_p5));
  verilite_dsp_stub #(.WIDTH(4)) mac (.a(verilite_n9_p0), .b(verilite_n9_p1), .c(verilite_n9_p2), .result(verilite_n9_p3));
  assign verilite_n8_p0 [0:0] = clock_in;
  assign verilite_n8_p1 [0:0] = we;
  assign verilite_n8_p2 [1:0] = waddr;
  assign verilite_n8_p3 [3:0] = wdata;
  assign verilite_n8_p4 [1:0] = raddr;
  assign verilite_n9_p0 [3:0] = a;
  assign verilite_n9_p1 [3:0] = b;
  assign verilite_n9_p2 [3:0] = c;
  assign q [3:0] = verilite_n8_p5;
  assign result [3:0] = verilite_n9_p3;
endmodule

// T4-05 testbench
`timescale 1ns/1ns

module t405_behavior_tb;
  reg clock_in;
  reg we;
  reg [1:0] waddr;
  reg [3:0] wdata;
  reg [1:0] raddr;
  reg [3:0] a;
  reg [3:0] b;
  reg [3:0] c;
  wire [3:0] q;
  wire [3:0] result;
  integer sample = 0;
  string dump_path;

  t405_behavior dut (
    .clock_in(clock_in), .we(we), .waddr(waddr), .wdata(wdata), .raddr(raddr),
    .a(a), .b(b), .c(c), .q(q), .result(result)
  );

  task drive(
    input task_clock,
    input task_we,
    input [1:0] task_waddr,
    input [1:0] task_raddr,
    input [3:0] task_wdata,
    input [3:0] task_a,
    input [3:0] task_b,
    input [3:0] task_c
  );
    begin
      clock_in = task_clock;
      we = task_we;
      waddr = task_waddr;
      raddr = task_raddr;
      wdata = task_wdata;
      a = task_a;
      b = task_b;
      c = task_c;
      #1;
      $display("%0d q=%b result=%b", sample + 1, q, result);
      sample = sample + 1;
    end
  endtask

  initial begin
    if ($test$plusargs("dump_vcd")) begin
      if (!$value$plusargs("vcd=%s", dump_path)) begin
        dump_path = "T4_05_behavior.icarus.vcd";
      end
      $dumpfile(dump_path);
      $dumpvars(1, t405_behavior_tb);
    end
    #1;
    drive(0, 1, 0, 0, 4'h9,  4'hf, 4'hf, 4'h3);
    drive(1, 1, 0, 0, 4'h9,  4'hf, 4'hf, 4'h3);
    drive(0, 0, 2, 0, 4'h6,  4'h7, 4'h5, 4'h9);
    drive(1, 0, 2, 2, 4'h6,  4'h7, 4'h5, 4'h9);
    drive(0, 1, 2, 2, 4'h6,  4'h3, 4'h4, 4'hf);
    drive(1, 1, 2, 2, 4'h6,  4'h3, 4'h4, 4'hf);
    drive(0, 0, 2, 0, 4'h6,  4'hf, 4'hf, 4'hf);
    drive(1, 0, 2, 0, 4'h6,  4'hf, 4'hf, 4'hf);
    drive(0, 1, 3, 0, 4'hz,  4'hx, 4'h2, 4'h1);
    drive(1, 1, 3, 0, 4'hz,  4'hx, 4'h2, 4'h1);
    drive(0, 0, 3, 3, 4'hz,  4'hf, 4'hf, 4'h3);
    drive(1, 0, 3, 3, 4'hz,  4'hf, 4'hf, 4'h3);
    drive(0, 0, 3, 1, 4'hz,  4'h5, 4'h0, 4'h7);
    drive(0, 0, 3, 2'bx, 4'hz, 4'hf, 4'hf, 4'hf);
    drive(0, 1, 2, 2, 4'ha, 4'h8, 4'h8, 4'h8);
    drive(1, 1, 2, 2, 4'ha, 4'h8, 4'h8, 4'h8);
    $finish(0);
  end
endmodule
