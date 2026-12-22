-- Under --strict, an aggregate as the value of a single discrete range
-- choice in an aggregate of a one-dimensional array of composites is
-- DT0900 too: such a value may also be of the type of the aggregate
-- (LRM 9.3.3.3).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.m : work.p.mem
-- CHECK-NEXT: t.vhd:98..118: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  constant m : mem := (0 to 1 => ('0', '1', '0', '1'));
end;
