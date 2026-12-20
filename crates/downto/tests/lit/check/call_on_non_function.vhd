package p is
  type T is range 0 to 7;
  constant a : T := 1;
  constant b : T := a(0);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 82..86 Unresolved : T@20
-- CHECK: input.vhd:82..86: error[DT0302]: no interpretation matches the operand types
-- CHECK-NEXT: input.vhd:20..21: note: expected type declared here
