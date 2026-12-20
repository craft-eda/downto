package p is
  type T is range -10 to 10;
  constant b : T := -11;
  constant d : T := 10 + 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 62..65 Unresolved : T@20
-- CHECK-NEXT: 87..93 Arithmetic : T@20
-- CHECK: input.vhd:62..65: error[DT0304]: literal outside subtype range
-- CHECK-NOT: input.vhd:87..93
