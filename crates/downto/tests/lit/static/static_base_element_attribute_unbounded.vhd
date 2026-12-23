-- The base type of an array type has, for a composite element subtype,
-- the base type of that element subtype as its element subtype, whether
-- the array definition is unbounded or constrained, and so again at every
-- depth: 'ELEMENT of 'BASE of such a type is an unconstrained subtype like
-- the element base type itself, while 'ELEMENT of the type is the element
-- subtype as declared (LRM 5.3.2.1, 16.2.2, 16.2.3).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.bu entity t.vhd
-- CHECK-NEXT: work.bu(a) architecture t.vhd
-- CHECK-NEXT:   subtype lw : subtype local
-- CHECK-NEXT:   69..79 3 downto 0 : local
-- CHECK-NEXT:   69..70 3 : local
-- CHECK-NEXT:   78..79 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   type l2 : subtype none
-- CHECK-NEXT:   171..177 0 to 1 : local
-- CHECK-NEXT:   171..172 0 : local
-- CHECK-NEXT:   176..177 1 : local
-- CHECK-NEXT:   type ca : subtype local
-- CHECK-NEXT:   200..206 0 to 1 : local
-- CHECK-NEXT:   200..201 0 : local
-- CHECK-NEXT:   205..206 1 : local
-- CHECK-NEXT:   214..220 0 to 1 : local
-- CHECK-NEXT:   214..215 0 : local
-- CHECK-NEXT:   219..220 1 : local
-- CHECK-NEXT:   subtype x : subtype none
-- CHECK-NEXT:   subtype y : subtype none
-- CHECK-NEXT:   subtype x2 : subtype none
-- CHECK-NEXT:   subtype x3 : subtype none
-- CHECK-NEXT:   subtype x4 : subtype none
-- CHECK-NEXT:   subtype z : subtype local
-- CHECK-NEXT:   subtype z2 : subtype local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity bu is
end;
architecture a of bu is
  subtype lw is bit_vector(3 downto 0);
  type la is array (natural range <>) of lw;
  type l2 is array (natural range <>) of la(0 to 1);
  type ca is array (0 to 1) of la(0 to 1);
  subtype x is la'base'element;
  subtype y is bit_vector;
  subtype x2 is l2'base'element;
  subtype x3 is l2'base'element'element;
  subtype x4 is ca'base'element'element;
  subtype z is la'element;
  subtype z2 is l2'element'element;
begin
end;
