package p is
  type T is range 0 to 7;
  type U is range 0 to 7;
  constant a : T := 1;
  constant b : U := a;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 85..86 Literal : T@20
-- CHECK: 108..109 Unresolved : U@46
-- CHECK: input.vhd:108..109: error[DT0302]: no interpretation matches the required types
-- CHECK-NEXT: input.vhd:46..47: note: expected type declared here
-- CHECK-NEXT: input.vhd:20..21: note: candidate result type declared here
