-- Process declarations are local to the process (LRM 12.2) and not visible
-- in concurrent statements.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..67 integer -> std.standard.integer@type
-- CHECK-NEXT: 106..113 integer -> std.standard.integer@type
-- CHECK-NEXT: 150..151 s -> work.e(a).s@signal
-- CHECK-NEXT: 155..156 v -> unresolved
-- CHECK-NEXT: e.vhd:155..156: error[DT0206]: v is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : integer;
begin
  p : process
    variable v : integer;
  begin
    wait;
  end process;
  s <= v;
end architecture;
