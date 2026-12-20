-- The instantiation list of a configuration specification may list several
-- instantiation labels of the enclosing block (LRM 7.3.1).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 117..120 top -> work.top@entity
-- CHECK-NEXT: 161..164 bit -> std.standard.bit@type
-- CHECK-NEXT: 190..192 u1 -> work.top(rtl).u1@label
-- CHECK-NEXT: 194..196 u2 -> work.top(rtl).u2@label
-- CHECK-NEXT: 199..203 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 215..219 work -> work@library
-- CHECK-NEXT: 220..224 leaf -> work.leaf@entity
-- CHECK-NEXT: 239..242 bit -> std.standard.bit@type
-- CHECK-NEXT: 257..261 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 272..273 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 283..287 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 298..299 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
  component comp is
    port (i : in bit);
  end component;
  for u1, u2 : comp use entity work.leaf;
  signal s : bit;
begin
  u1 : comp port map (s);
  u2 : comp port map (s);
end;
