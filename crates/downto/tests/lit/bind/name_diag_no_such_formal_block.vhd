-- The formals of a block's port map shall be the block's own ports
-- (LRM 11.2, 6.5.7.3); z is not one.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 103..106 bit -> std.standard.bit@type
-- CHECK-NEXT: 110..113 '0' -> overloaded(2)
-- CHECK-NEXT: 130..131 z -> unresolved
-- CHECK-NEXT: 135..136 x -> work.e(a).x@signal
-- CHECK-NEXT: e.vhd:130..131: error[DT0219]: z is not a formal of the block
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal x : bit;
begin
  b : block is
    port (q : in bit := '0');
    port map (z => x);
  begin
  end block;
end architecture;
