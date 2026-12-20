-- The implicit GUARD signal of a block is visible in nested blocks (LRM 11.2,
-- 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 28..35 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 44..47 bit -> std.standard.bit@type
-- CHECK-NEXT: 57..60 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 93..94 e -> work.e@entity
-- CHECK-NEXT: 121..123 en -> work.e.en@port
-- CHECK-NEXT: 167..168 q -> work.e.q@port
-- CHECK-NEXT: 172..173 d -> work.e.d@port
-- CHECK-NEXT: 179..184 guard -> work.e(a).outer.guard@guard
-- CHECK-NEXT: 190..193 '0' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  port (en : in boolean; d : in bit; q : out bit);
end entity;
architecture a of e is
begin
  outer : block (en)
  begin
    inner : block
    begin
      q <= d when guard else '0';
    end block;
  end block;
end architecture;
