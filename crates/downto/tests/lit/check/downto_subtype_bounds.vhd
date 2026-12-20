package p is
  type T is range 0 to 7;
  subtype S is T range 3 downto 0;
  constant a : S := 3;
  constant b : S := 4;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 94..95 Literal : T@20
-- CHECK: 117..118 Unresolved : T@20
-- CHECK: input.vhd:117..118: error[DT0304]: literal outside subtype range
