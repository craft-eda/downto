-- Under --strict a file of a subtype that gives the ranges its base type leaves
-- open in an element is DT0919: the operations of the file have parameters of
-- the base type, whose values the text does not admit in a file (LRM 5.5.1,
-- 5.5.2). file_of_constrained_subtype.vhd runs the same input in the default
-- mode.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:233..237: error[DT0919]: the subtype of the values of this file is constrained, but its base type words has an element subtype that is not fully constrained, which LRM 5.5.1 requires of the base type
-- CHECK-NEXT: t.vhd:260..265: error[DT0919]: the subtype of the values of this file is constrained, but its base type packet is not fully constrained, which LRM 5.5.1 requires of the base type
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  subtype pair is words(0 to 1)(0 to 7);
  type packet is record
    data : bit_vector;
  end record;
  subtype short is packet(data(0 to 7));
  type f1 is file of pair;
  type f2 is file of short;
end;
