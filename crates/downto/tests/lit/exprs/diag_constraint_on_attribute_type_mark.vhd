-- A constraint imposed on a type mark written as an attribute adds to the
-- constraints of the subtype the attribute denotes (LRM 5.3.2.2, 6.3,
-- 16.2.3): `(open)` keeps the index range 0 to 1 that ul'element has, so
-- xs, like ys over the named subtype c, gives the index range of
-- xs'length. ub'element is unconstrained, so ws leaves its index range
-- open and ws'length is DT0330 (LRM 16.2.3); a constraint that gives the
-- index range (vs) is allowed.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: 396..405 ys'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 434..443 xs'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 472..481 ws'length : error
-- CHECK-NEXT: 510..519 vs'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: t.vhd:472..481: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not a partially constrained subtype of array type u2
-- CHECK-NOT: error
-- FILE: t.vhd
package b2 is
  type u2 is array (natural range <>) of bit_vector;
  type ul is array (natural range <>) of u2(0 to 1);
  type ub is array (natural range <>) of u2;
  subtype c is u2(0 to 1);
  subtype xs is ul'element(open)(3 downto 0);
  subtype ys is c(open)(3 downto 0);
  subtype ws is ub'element(open)(3 downto 0);
  subtype vs is ub'element(0 to 2)(3 downto 0);
  constant ky : natural := ys'length;
  constant kx : natural := xs'length;
  constant kw : natural := ws'length;
  constant kv : natural := vs'length;
end package;
