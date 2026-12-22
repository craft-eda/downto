-- Under --strict, an aggregate given positionally in an aggregate of a
-- one-dimensional array of composites is DT0900: it may be of the element
-- type or of the type of the outer aggregate (LRM 9.3.3.3), its type must
-- come from the context alone (LRM 9.3.3.1), and two interpretations make
-- the occurrence illegal (LRM 12.5). It is still typed as an element.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.m : work.p.mem
-- CHECK-NEXT: constant work.p.r : work.p.pairs
-- CHECK-NEXT: t.vhd:209..229: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NEXT: t.vhd:263..272: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NEXT: t.vhd:274..293: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  type pair is record
    a : integer;
    b : bit_vector(0 to 1);
  end record;
  type pairs is array (0 to 1) of pair;
  constant m : mem := (('0', '1', '0', '1'), x"A");
  constant r : pairs := ((1, "00"), (a => 2, b => "01"));
end;
