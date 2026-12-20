package p is
  type T is range 0 to 7;
  subtype S is T range 3 downto 0;
  subtype N is S range 8 to 7;
  subtype Bad is S range 1 to 4;
  constant z : N := 0;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 158..159 Unresolved : T@20
-- CHECK: input.vhd:115..118: error[DT0303]: incompatible subtype constraint
-- CHECK-NEXT: input.vhd:158..159: error[DT0304]: literal outside subtype range
