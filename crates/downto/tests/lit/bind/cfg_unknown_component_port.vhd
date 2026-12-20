-- A named formal must be a port of the instantiated component (LRM 6.5.7.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 83..86 bit -> std.standard.bit@type
-- CHECK-NEXT: 119..122 bit -> std.standard.bit@type
-- CHECK-NEXT: 136..140 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 151..152 j -> unresolved
-- CHECK-NEXT: 156..157 s -> work.top(rtl).s@signal
-- CHECK-NOT: error
-- CHECK: e.vhd:151..152: error[DT0219]: j is not a formal of component comp
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
    port (i : in bit);
  end component;
  signal s : bit;
begin
  u : comp port map (j => s);
end;
