-- A loop label is implicitly declared at the beginning of the process
-- declarative part, so a variable of the same name is a homograph (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 80..87 integer -> std.standard.integer@type
-- CHECK-NEXT: e.vhd:76..77: error[DT0216]: l is already declared in this declarative region
-- CHECK-NEXT: e.vhd:101..102: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
    variable l : integer;
  begin
    l : for i in 0 to 1 loop
    end loop;
    wait;
  end process;
end architecture;
