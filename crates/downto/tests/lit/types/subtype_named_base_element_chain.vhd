-- A subtype declared by an attribute chain that ends at a base type is
-- shown as that base type, T'base, where the declaration of T declares a
-- subtype of an anonymous type (LRM 5.3.2.1), so that it stays distinct
-- from the subtype the mark T denotes. Its element subtype is the base
-- type of a composite element subtype: x2'element is bit_vector, not lw.
-- A base type that its type declaration names alone, as bit_vector, is
-- shown by its name.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: subtype work.p.x2 : work.p.la'base
-- CHECK-NEXT: subtype work.p.y2 : std.standard.bit_vector
-- CHECK-NEXT: subtype work.p.z2 : work.p.x2(0 to 1) (base work.p.la'base)
-- CHECK-NEXT: subtype work.p.xc : work.p.c8'base
-- CHECK-NEXT: subtype work.p.q2 : work.p.la(0 to 1)
-- CHECK-NEXT: subtype work.p.v2 : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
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
  subtype xc is ac'base'element;
  subtype q2 is la(0 to 1);
  subtype v2 is la'base'element;
end package;
