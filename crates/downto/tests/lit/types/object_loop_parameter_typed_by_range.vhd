-- A loop parameter takes the type of its discrete range (LRM 10.10).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK-NEXT: loop-parameter work.e(a).process#1.loop.c : std.standard.character
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
  begin
    for i in 0 to 3 loop
    end loop;
    for c in character'('a') to 'z' loop
    end loop;
    wait;
  end process;
end;
