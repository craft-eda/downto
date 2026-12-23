-- A subtype declared by an attribute chain that ends at a base type
-- denotes that base type (LRM 5.3.2.1), and keeps denoting it where a
-- later declaration or attribute names the subtype: its element subtype
-- is the base type of a composite element subtype, an unbounded array
-- type, so 'LENGTH of it is reported as the chain written in place is
-- (x2'element, y2, z2'element against l2'base'element'element; LRM
-- 16.2.3). The base type of a constrained array type is unbounded too
-- (xc against ac'base'element). An index constraint on such a subtype
-- constrains the base type, whose element is unconstrained, so w2 takes
-- an element constraint and w2'element, z2 and the element of a subtype
-- of la are constrained.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: t.vhd:449..466: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: t.vhd:495..525: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: t.vhd:554..563: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: t.vhd:592..609: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type bit_vector
-- CHECK-NEXT: t.vhd:638..647: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type c8
-- CHECK-NEXT: t.vhd:676..698: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type c8
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  subtype lw is bit_vector(3 downto 0);
  type la is array (natural range <>) of lw;
  type l2 is array (natural range <>) of la(0 to 1);
  type c8 is array (0 to 7) of bit;
  type ac is array (natural range <>) of c8;
  subtype x2 is l2'base'element;
  subtype y2 is x2'element;
  subtype z2 is x2(0 to 1);
  subtype w2 is x2(0 to 1)(3 downto 0);
  subtype xc is ac'base'element;
  subtype q2 is la(0 to 1);
  constant k1 : integer := x2'element'length;
  constant k2 : integer := l2'base'element'element'length;
  constant k3 : integer := y2'length;
  constant k4 : integer := z2'element'length;
  constant k5 : integer := xc'length;
  constant k6 : integer := ac'base'element'length;
  constant k7 : integer := w2'element'length;
  constant k8 : integer := z2'length;
  constant k9 : integer := q2'element'length;
end package;
