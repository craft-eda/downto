package p is
  subtype S is integer range 0 to 7;
  function f(x : S) return integer;
  function f(y : integer) return S;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:97..98: error[DT0208]: duplicate function signature
