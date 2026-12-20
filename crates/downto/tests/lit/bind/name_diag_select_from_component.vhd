-- A component declaration is not among the constructs an expanded name may
-- select from (LRM 8.3), so its ports are not reachable as c.p.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 81..84 bit -> std.standard.bit@type
-- CHECK-NEXT: 117..120 bit -> std.standard.bit@type
-- CHECK-NEXT: 130..131 s -> work.e(a).s@signal
-- CHECK-NEXT: 135..136 c -> work.e(a).c@component
-- CHECK-NEXT: 137..138 p -> unresolved
-- CHECK-NEXT: e.vhd:137..138: error[DT0215]: component c cannot be selected from
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  component c is
    port (p : in bit);
  end component;
  signal s : bit;
begin
  s <= c.p;
end architecture;
