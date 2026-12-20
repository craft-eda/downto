-- A component instantiation with a map aspect names a component; an
-- undeclared name is reported as a missing component (LRM 11.7.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 59..62 bit -> std.standard.bit@type
-- CHECK-NEXT: 76..80 nope -> unresolved
-- CHECK-NEXT: 91..92 s -> work.top(rtl).s@signal
-- CHECK-NOT: error
-- CHECK: e.vhd:76..80: error[DT0217]: no component nope is visible
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  signal s : bit;
begin
  u : nope port map (s);
end;
