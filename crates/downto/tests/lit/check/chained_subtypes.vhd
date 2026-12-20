package p is
  type A is range 0 to 3;
  subtype B is A range 3 downto 1;
  subtype C is B range 2 downto 2;
  constant ok : C := 2;
  constant lo : C := 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 130..131 Literal : A@20
-- CHECK-NEXT: 154..155 Unresolved : A@20
-- CHECK: input.vhd:154..155: error[DT0304]
