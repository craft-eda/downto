-- A process label can prefix an expanded name within the process (LRM 8.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 84..91 integer -> std.standard.integer@type
-- CHECK-NEXT: 105..106 p -> work.e(a).p@label
-- CHECK-NEXT: 107..108 v -> work.e(a).p.v@variable
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  p : process
    variable v : integer;
  begin
    p.v := 1;
    wait;
  end process;
end architecture;
