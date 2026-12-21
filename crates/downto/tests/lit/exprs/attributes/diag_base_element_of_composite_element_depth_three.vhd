-- Three 'ELEMENT steps from 'BASE through nested array types still reach
-- the unconstrained base type of the innermost composite element (LRM
-- 5.3.2.1), no prefix of 'LEFT (LRM 16.2.3). Both reference tools accept it.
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
-- CHECK-NEXT: 119..125 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 119..120 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 124..125 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 159..194 t'base'element'element'element'left : error
-- CHECK-NEXT: t.vhd:159..194: error[DT0330]: the prefix of 'left must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type m is array (0 to 1) of bit_vector(3 downto 0);
  type a is array (0 to 1) of m;
  type t is array (0 to 1) of a;
  constant k : natural := t'base'element'element'element'left;
end package;
