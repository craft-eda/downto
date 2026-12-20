-- Named association formals in the maps of a component instantiation denote
-- the local generics and ports of the component (LRM 6.5.7.1, 11.7.1); actuals
-- are resolved in the instantiating scope, so i => i binds the entity port.
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 73..76 top -> work.top@entity
-- CHECK-NEXT: 117..124 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 149..152 bit -> std.standard.bit@type
-- CHECK-NEXT: 162..165 bit -> std.standard.bit@type
-- CHECK-NEXT: 197..201 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 215..216 w -> formal work.top(rtl).comp.w@generic
-- CHECK-NEXT: 233..234 i -> formal work.top(rtl).comp.i@port
-- CHECK-NEXT: 238..239 i -> work.top.i@port
-- CHECK-NEXT: 241..242 o -> formal work.top(rtl).comp.o@port
-- CHECK-NEXT: 246..247 o -> work.top.o@port
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity top is
  port (i : in bit; o : out bit);
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit; o : out bit);
  end component;
begin
  u : comp generic map (w => 2) port map (i => i, o => o);
end;
