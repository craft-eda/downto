-- A for-generate parameter is declared in the generate statement body region
-- (LRM 11.8, 12.1) and is directly visible inside it.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..70 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 121..122 v -> work.e(a).v@signal
-- CHECK-NEXT: 123..124 i -> work.e(a).g.i@generate-parameter
-- CHECK-NEXT: 129..132 '0' -> overloaded(2)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal v : bit_vector(0 to 3);
begin
  g : for i in 0 to 3 generate
    v(i) <= '0';
  end generate;
end architecture;
