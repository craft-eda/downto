-- A missing entity or configuration in an instantiation is reported by the
-- unit index (LRM 13.5); bind does not report it again, nor the formals it
-- cannot look up.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 66..70 work -> work@library
-- CHECK-NEXT: 71..78 nowhere -> unresolved
-- CHECK-NEXT: 89..90 x -> unresolved
-- CHECK-NEXT: 122..126 work -> work@library
-- CHECK-NEXT: 127..132 nocfg -> unresolved
-- CHECK-NEXT: 143..144 y -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:71..78: error[DT0202]: no design unit work.nowhere
-- CHECK-NEXT: e.vhd:127..132: error[DT0202]: no design unit work.nocfg
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
begin
  u1 : entity work.nowhere port map (x => open);
  u2 : configuration work.nocfg port map (y => open);
end;
