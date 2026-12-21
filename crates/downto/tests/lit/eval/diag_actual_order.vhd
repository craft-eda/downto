-- The actuals of a call are evaluated before its body runs (LRM 4.2.2.1),
-- one after another. An error in an actual evaluated before one that reads
-- a generic is certain whatever the generic is, so it is reported
-- (`overflow`, DT0403); once an actual reads the generic, the call defers
-- (`ok_overflow`).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).overflow : error
-- CHECK-NEXT:   constant work.e(a).ok_overflow : deferred (generic)
-- CHECK-NEXT: t.vhd:198..214: error[DT0403]: the result of "+" is not a value of its type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : integer := 1);
end entity;
architecture a of e is
  function f (x, y : integer) return integer is
  begin
    return y;
  end function;
  constant overflow : integer := f(integer'high + 1, g);
  constant ok_overflow : integer := f(integer'high - 1, g);
begin
end architecture;
