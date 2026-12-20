-- An entity and its architecture, with the architecture's dependency and the analysis order.
-- RUN: downto units top.vhd | FileCheck %s
-- CHECK: work.top entity top.vhd:0..25
-- CHECK-NEXT: arch rtl top.vhd:27..77
-- CHECK-NEXT: deps work.top
-- CHECK-NEXT: order work.top
-- CHECK-NEXT: order work.top(rtl)
-- CHECK-NOT: {{[a-z]+}}
-- FILE: top.vhd
entity top is
end entity;

architecture rtl of top is
begin
end architecture;
