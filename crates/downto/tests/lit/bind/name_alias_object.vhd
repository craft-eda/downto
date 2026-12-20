-- An object alias denotes a view of the object named after is (LRM 6.6.2);
-- uses of the alias name denote the alias declaration.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..70 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 97..107 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 123..124 v -> work.e(a).v@signal
-- CHECK-NEXT: 146..148 hi -> work.e(a).hi@alias
-- CHECK-NEXT: 155..156 v -> work.e(a).v@signal
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal v : bit_vector(7 downto 0);
  alias hi : bit_vector(3 downto 0) is v(7 downto 4);
begin
  hi(0) <= v(0);
end architecture;
