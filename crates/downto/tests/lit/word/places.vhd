-- Every item has the places of its process and of the assignments that give
-- it, every expression and refusal its own (WS-14).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process l in block 0 at t.vhd:101..102: items 0
-- CHECK-NEXT: item 0: assign x : type 0, start run, from t.vhd:101..102
-- CHECK-NEXT: data: select (a = '1'): (a and b), else b
-- CHECK-NEXT: process in block 0 at t.vhd:141..173: refused (delay) at t.vhd:160..161: the waveform has 2 elements
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: sources of x: item 0; unresolved
-- CHECK-NEXT: sources of y: process 1; unresolved
-- CHECK-NEXT: t.vhd:160..161: warning[DT0710]: the driver of y has no item: the waveform has 2 elements (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (a, b : in bit; x, y : out bit);
end entity;
architecture rtl of top is
begin
  l : x <= a and b when a = '1' else b;
  y <= a after 1 ns, b after 2 ns;
end architecture;
