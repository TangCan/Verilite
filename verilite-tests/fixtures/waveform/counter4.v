// counter4.v —— 4 位加法计数器的 Icarus testbench（设计 §12.2 的 golden 口径）。
//
// 刻度换算：`#1 clk = ~clk` 让上升沿每 2ns 一次，对应 Verilite 主时钟 `period_cycles = 1`
// （一次 `step_cycle` = 2 tick）。本 testbench 第 N 行打印第 N 个上升沿之后的 `q`，
// Verilite 侧对应 tick `2N`——第一个上升沿落在 tick 0（需求 §4.6.7），故第 0 行是 4'b0001。
// `q` 的初值 4'b0000 对应 DFF 参数 `init`，Verilite 把它记进波形历史的第一条（bootstrap
// 落的上电值），不进本表的沿序。
//
// 重新生成：`iverilog -o counter4 counter4.v && vvp counter4 > counter4.golden.txt`，
// 再把本注释块以 `#` 前缀写回 golden 文件头。
//
// **现状**：`counter4.golden.txt` 已由 Icarus Verilog 14.0 在本机实际重跑核对一致。
// CI 的 golden 作业仍须独立留证；两者不能相互替代。
`timescale 1ns/1ns

module counter4_tb;
   reg clk = 1'b0;
   reg [3:0] q = 4'b0000;
   integer edge_count = 0;
   integer sample_tick = 0;

   always #1 clk = ~clk;

   always @(posedge clk) begin
      q <= q + 4'b0001;
      sample_tick = edge_count;
      // $strobe 在非阻塞赋值之后取值，打印的即沿后的新状态。
      $strobe("%0d 4'b%04b", sample_tick, q);
      edge_count = edge_count + 1;
   end

   initial begin
      repeat (16) @(posedge clk);
      #1 $finish(0);
   end
endmodule
