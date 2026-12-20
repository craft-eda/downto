-- DT0111 applies to generic and port maps as well as calls.
-- RUN: not downto hir --bodies e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label u statement
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: u: instance entity work.leaf generic map ((=> w 1) 2) port map ((=> a open) b)
-- CHECK-NEXT: e.vhd:90..91: error[DT0111]: positional association after a named association
-- CHECK-NEXT: e.vhd:114..115: error[DT0111]: positional association after a named association
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end;
architecture a of e is
begin
  u : entity work.leaf generic map (w => 1, 2) port map (a => open, b);
end;
