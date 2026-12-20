-- Entity declarative and statement parts.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 ports
-- CHECK-NEXT: 0 signal clk in : (subtype bit)
-- CHECK-NEXT: 1 label chk statement
-- CHECK-NEXT: 2 label mon process
-- CHECK-NEXT: 3 constant k : (subtype integer) := 2
-- CHECK-NEXT: process mon
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
  port (clk : in bit);
  constant k : integer := 2;
begin
  chk : assert k > 0;
  mon : process (clk) begin end process;
end entity;
