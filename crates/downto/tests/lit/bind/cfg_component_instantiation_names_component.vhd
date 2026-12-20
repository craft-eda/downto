-- The instantiated unit of a component instantiation statement, with or
-- without the reserved word component, is a component name (LRM 11.7.1).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 83..86 bit -> std.standard.bit@type
-- CHECK-NEXT: 119..122 bit -> std.standard.bit@type
-- CHECK-NEXT: 137..141 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 152..153 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 173..177 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 188..189 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
    port (i : in bit);
  end component;
  signal s : bit;
begin
  u1 : comp port map (s);
  u2 : component comp port map (s);
end;
