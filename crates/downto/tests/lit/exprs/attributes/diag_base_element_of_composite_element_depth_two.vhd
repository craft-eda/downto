-- The base type's element of an array of arrays is a base type, and so is
-- its composite element in turn (LRM 5.3.2.1): two 'ELEMENT steps from 'BASE
-- reach an unconstrained array, no prefix of 'LENGTH (LRM 16.2.3). Both
-- reference tools accept it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 32..38 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 32..33 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 37..38 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 54..64 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 54..55 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 63..64 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 86..92 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 86..87 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 91..92 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 126..155 a'base'element'element'length : error
-- CHECK-NEXT: t.vhd:126..155: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type m is array (0 to 1) of bit_vector(3 downto 0);
  type a is array (0 to 1) of m;
  constant k : integer := a'base'element'element'length;
end package;
