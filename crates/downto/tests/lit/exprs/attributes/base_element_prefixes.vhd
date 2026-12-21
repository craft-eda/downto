-- 'ELEMENT of an array type with a constrained composite element is
-- constrained, and the base type's element of a scalar element is that
-- element (LRM 5.3.2.1, 16.2.3). Both reference tools accept this.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 32..38 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 32..33 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 37..38 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 54..64 1 downto 0 : std.standard.integer range
-- CHECK-NEXT: 54..55 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 63..64 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 118..128 1 downto 0 : std.standard.integer range
-- CHECK-NEXT: 118..119 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 127..128 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 150..156 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 150..151 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 155..156 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 193..209 a'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 238..254 u'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 279..306 a'base'element'element'left : std.standard.bit attribute left
-- CHECK-NEXT: 331..350 s'base'element'left : std.standard.bit attribute left
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a is array (0 to 3) of bit_vector(1 downto 0);
  type u is array (natural range <>) of bit_vector(1 downto 0);
  type s is array (0 to 3) of bit;
  constant k1 : integer := a'element'length;
  constant k2 : integer := u'element'length;
  constant k3 : bit := a'base'element'element'left;
  constant k4 : bit := s'base'element'left;
end package;
