package a is
  type T is range 0 to 3;
end;
package b is
  type T is range 0 to 3;
end;
use work.a.all;
use work.b.all;
package c is
  constant x : T := 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:148..149: error[DT0207]: ambiguous type mark
