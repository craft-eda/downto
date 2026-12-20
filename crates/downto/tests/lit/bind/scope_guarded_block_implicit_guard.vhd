-- A guarded block implicitly declares the signal GUARD in its region (LRM 11.2).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 28..31 bit -> std.standard.bit@type
-- CHECK-NEXT: 40..43 bit -> std.standard.bit@type
-- CHECK-NEXT: 53..56 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 89..90 e -> work.e@entity
-- CHECK-NEXT: 113..115 en -> work.e.en@port
-- CHECK-NEXT: 118..121 '1' -> overloaded(2)
-- CHECK-NEXT: 135..136 q -> work.e.q@port
-- CHECK-NEXT: 148..149 d -> work.e.d@port
-- CHECK-NEXT: 166..171 guard -> work.e(a).b.guard@guard
-- CHECK-NEXT: 175..176 d -> work.e.d@port
-- CHECK-NEXT: 179..182 '1' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  port (en : in bit; d : in bit; q : out bit);
end entity;
architecture a of e is
begin
  b : block (en = '1')
  begin
    q <= guarded d;
    assert not GUARD or d = '1';
  end block;
end architecture;
