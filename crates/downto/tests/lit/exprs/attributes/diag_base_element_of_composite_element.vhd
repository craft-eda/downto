-- The element of the base type of an array type with a composite element
-- is the unconstrained base type of that element (LRM 5.3.2.1), so it is no
-- prefix of 'LENGTH (LRM 16.2.3). Both reference tools accept it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 32..38 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 32..33 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 37..38 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 54..64 1 downto 0 : std.standard.integer range
-- CHECK-NEXT: 54..55 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 63..64 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 93..114 a'base'element'length : error
-- CHECK-NEXT: t.vhd:93..114: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a is array (0 to 3) of bit_vector(1 downto 0);
  constant k : integer := a'base'element'length;
end package;
