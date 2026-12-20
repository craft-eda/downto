package p is
  type T is range 0 to 4;
  type U is range 0 to 4;
  function f(x : T) return integer;
  function f(x : U) return integer;
  constant v : T := 0;
  constant ok : integer := f(v);
  constant amb : integer := f(1);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 157..158 Literal : T@20
-- CHECK-NEXT: 187..191 Call : integer
-- CHECK-NEXT: 221..225 Unresolved : integer
-- CHECK: input.vhd:221..225: error[DT0305]: ambiguous expression
