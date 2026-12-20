-- In the binding indication of a configuration specification the formals are
-- the entity's ports and the actuals may name the component's local ports
-- (LRM 7.3.2.2, 12.3).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 117..120 top -> work.top@entity
-- CHECK-NEXT: 161..164 bit -> std.standard.bit@type
-- CHECK-NEXT: 190..191 u -> work.top(rtl).u@label
-- CHECK-NEXT: 194..198 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 210..214 work -> work@library
-- CHECK-NEXT: 215..219 leaf -> work.leaf@entity
-- CHECK-NEXT: 220..221 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 233..234 i -> formal work.leaf.i@port
-- CHECK-NEXT: 238..239 p -> work.top(rtl).comp.p@port
-- CHECK-NEXT: 255..258 bit -> std.standard.bit@type
-- CHECK-NEXT: 272..276 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 287..288 s -> work.top(rtl).s@signal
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
    port (p : in bit);
  end component;
  for u : comp use entity work.leaf(a) port map (i => p);
  signal s : bit;
begin
  u : comp port map (s);
end;
