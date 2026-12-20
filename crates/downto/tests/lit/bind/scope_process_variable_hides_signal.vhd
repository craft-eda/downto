-- A process declaration hides a homograph in the architecture within the
-- process (LRM 12.3); outside the process the signal is visible.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..67 integer -> std.standard.integer@type
-- CHECK-NEXT: 106..113 integer -> std.standard.integer@type
-- CHECK-NEXT: 127..128 s -> work.e(a).p.s@variable
-- CHECK-NEXT: 162..163 s -> work.e(a).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : integer;
begin
  p : process
    variable s : integer;
  begin
    s := 1;
    wait;
  end process;
  s <= 2;
end architecture;
