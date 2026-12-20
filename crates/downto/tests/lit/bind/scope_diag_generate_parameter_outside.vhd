-- The scope of a generate parameter ends with its generate statement (LRM 12.2),
-- so a use after the generate is not declared.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..70 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 135..136 v -> work.e(a).v@signal
-- CHECK-NEXT: 137..138 i -> unresolved
-- CHECK-NEXT: 143..146 '0' -> overloaded(2)
-- CHECK-NEXT: e.vhd:137..138: error[DT0206]: i is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal v : bit_vector(0 to 3);
begin
  g : for i in 0 to 3 generate
  end generate;
  v(i) <= '0';
end architecture;
