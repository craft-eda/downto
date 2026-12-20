-- The component name of a component instantiation must denote a component
-- declaration (LRM 11.7.1); a signal is the wrong kind of declaration.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 59..62 bit -> std.standard.bit@type
-- CHECK-NEXT: 76..77 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 88..89 s -> work.top(rtl).s@signal
-- CHECK-NOT: error
-- CHECK: e.vhd:76..77: error[DT0218]: s denotes signal s, not a component
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  signal s : bit;
begin
  u : s port map (s);
end;
