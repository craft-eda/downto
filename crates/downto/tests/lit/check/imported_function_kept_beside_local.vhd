package defs is
  type T is range 0 to 7;
  function f(x : T) return integer;
end;
use work.defs.all;
package user is
  type V is range 0 to 7;
  function f(x : V) return integer;
  constant tv : T := 1;
  constant n : integer := f(tv);
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 201..202 Literal : T@23
-- CHECK-NEXT: 230..235 Call : integer
