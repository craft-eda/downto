-- Nested 'ELEMENT steps from an array type reach constrained element
-- subtypes, and from 'BASE reach scalar elements, whose scalar attributes
-- apply (LRM 5.3.2.1, 16.2.2, 16.2.3). Both reference tools accept this.
-- RUN: downto exprs t.vhd | FileCheck %s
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
-- CHECK-NEXT: 160..184 a'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 213..245 t'element'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 274..296 t'element'element'left : std.standard.integer attribute left
-- CHECK-NEXT: 321..356 a'base'element'element'element'left : std.standard.bit attribute left
-- CHECK-NEXT: 381..425 t'base'element'element'element'element'right : std.standard.bit attribute right
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type m is array (0 to 1) of bit_vector(3 downto 0);
  type a is array (0 to 1) of m;
  type t is array (0 to 1) of a;
  constant k1 : integer := a'element'element'length;
  constant k2 : integer := t'element'element'element'length;
  constant k3 : natural := t'element'element'left;
  constant k4 : bit := a'base'element'element'element'left;
  constant k5 : bit := t'base'element'element'element'element'right;
end package;
