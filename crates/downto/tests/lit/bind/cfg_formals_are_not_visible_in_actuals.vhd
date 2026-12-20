-- The component's local generics and ports are visible only as formals
-- (LRM 12.3); an actual naming one of them is not declared in the
-- instantiating architecture.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 83..90 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 101..108 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 133..136 bit -> std.standard.bit@type
-- CHECK-NEXT: 146..149 bit -> std.standard.bit@type
-- CHECK-NEXT: 182..185 bit -> std.standard.bit@type
-- CHECK-NEXT: 199..203 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 217..218 w -> formal work.top(rtl).comp.w@generic
-- CHECK-NEXT: 222..223 d -> unresolved
-- CHECK-NEXT: 235..236 i -> formal work.top(rtl).comp.i@port
-- CHECK-NEXT: 240..241 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 243..244 o -> formal work.top(rtl).comp.o@port
-- CHECK-NEXT: 248..249 i -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:222..223: error[DT0206]: d is not declared
-- CHECK-NEXT: e.vhd:248..249: error[DT0206]: i is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1; d : natural := 2);
    port (i : in bit; o : out bit);
  end component;
  signal s : bit;
begin
  u : comp generic map (w => d) port map (i => s, o => i);
end;
