-- An inner block signal hides the outer one (LRM 12.3); the outer block label
-- reaches the hidden signal by expanded name (LRM 8.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 84..87 bit -> std.standard.bit@type
-- CHECK-NEXT: 132..135 bit -> std.standard.bit@type
-- CHECK-NEXT: 153..154 s -> work.e(a).outer.inner.s@signal
-- CHECK-NEXT: 158..163 outer -> work.e(a).outer@label
-- CHECK-NEXT: 164..165 s -> work.e(a).outer.s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  outer : block
    signal s : bit;
  begin
    inner : block
      signal s : bit;
    begin
      s <= outer.s;
    end block;
  end block;
end architecture;
