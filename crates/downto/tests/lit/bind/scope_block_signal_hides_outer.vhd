-- A block declaration hides a homograph of the enclosing architecture within the
-- block only (LRM 12.3); after the block the outer signal is visible again.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 98..105 integer -> std.standard.integer@type
-- CHECK-NEXT: 119..120 s -> work.e(a).b.s@signal
-- CHECK-NEXT: 142..143 s -> work.e(a).s@signal
-- CHECK-NEXT: 147..150 '1' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b : block
    signal s : integer;
  begin
    s <= 1;
  end block;
  s <= '1';
end architecture;
