-- An alias of another base type than its object is reported as that alone, and
-- not for its bounds (LRM 6.6.2).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:117..122: error[DT0313]: the subtype of an object alias must have the type of the object: level is not integer
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type level is (low, high);
  signal s : integer range 0 to 5;
  alias a1 : level is s;
begin
end;
