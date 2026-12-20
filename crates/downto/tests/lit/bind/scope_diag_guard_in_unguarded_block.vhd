-- Only a block with a guard expression declares GUARD (LRM 11.2); in an
-- unguarded block the name is not declared.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..30 bit -> std.standard.bit@type
-- CHECK-NEXT: 40..43 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 76..77 e -> work.e@entity
-- CHECK-NEXT: 111..112 q -> work.e.q@port
-- CHECK-NEXT: 116..117 d -> work.e.d@port
-- CHECK-NEXT: 123..128 guard -> unresolved
-- CHECK-NEXT: 134..137 '0' -> overloaded(2)
-- CHECK-NEXT: e.vhd:123..128: error[DT0206]: guard is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  port (d : in bit; q : out bit);
end entity;
architecture a of e is
begin
  b : block
  begin
    q <= d when guard else '0';
  end block;
end architecture;
