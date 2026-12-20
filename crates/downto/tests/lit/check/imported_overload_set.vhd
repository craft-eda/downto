package choices is
  type T is range -1 to 5;
  type Vec is array (3 downto 0) of T;
  function f return Vec;
  function f(x : integer) return integer;
  constant a : T := f(1);
  constant b : integer := f(1);
end;
library work;
use work.choices.f;
use work.choices.all;
package user is
  constant x : T := f(1);
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 172..176 Index : T@26
-- CHECK-NEXT: 204..208 Call : integer
-- CHECK-NEXT: 307..311 Index : T@26
