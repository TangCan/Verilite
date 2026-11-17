// V1：半加器 + 含 nand 的门级子电路。
// 覆盖点（需求 §9.1.2）：组合逻辑、`assign`、表达式子集、`nand` 一类门级原语。

module v1_nand_cell(a, b, ab, a_or_b);
  input a;
  input b;
  output ab;
  output a_or_b;
  wire n_ab;
  wire n_a;
  wire n_b;

  nand u_nand_ab (n_ab, a, b);
  not  u_not_ab  (ab, n_ab);
  not  u_not_a   (n_a, a);
  not  u_not_b   (n_b, b);
  nand u_nand_or (a_or_b, n_a, n_b);
endmodule

module v1_half_adder(a, b, co, so);
  input a;
  input b;
  output co;
  output so;
  wire ab;
  wire a_or_b;

  v1_nand_cell u_cell (.a(a), .b(b), .ab(ab), .a_or_b(a_or_b));

  assign so = (a & ~b) | (~a & b);
  assign co = ab & a_or_b;
endmodule
