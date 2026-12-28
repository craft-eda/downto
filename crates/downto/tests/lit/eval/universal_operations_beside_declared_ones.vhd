-- A declared function of INTEGER parameters hides the predefined one of INTEGER, not that of
-- universal_integer, whose profile is another (LRM 12.3, 16.3). The latter is called where
-- it fits, as a literal is converted only if no interpretation avoids that (LRM 9.3.6).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.mine package t.vhd
-- CHECK-NEXT: work.mine package body t.vhd
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: constant work.p.n = 1
-- CHECK-NEXT: constant work.p.a = "5" (1 to 1)
-- CHECK-NEXT: constant work.p.b = "mine" (1 to 4)
-- CHECK-NEXT: constant work.p.c = true
-- CHECK-NEXT: constant work.p.d = 42
-- CHECK-NEXT: constant work.p.e = "5" (1 to 1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package mine is
  function to_string(x : integer) return string;
  function minimum(l, r : integer) return integer;
end package;
package body mine is
  function to_string(x : integer) return string is
  begin
    return "mine";
  end function;
  function minimum(l, r : integer) return integer is
  begin
    return 42;
  end function;
end package body;
use work.mine.all;
package p is
  constant n : integer := 1;
  constant a : string := to_string(5);
  constant b : string := to_string(n);
  constant c : boolean := minimum(1, 2) = 1;
  constant d : integer := minimum(1, 2);
  alias of_integer is std.standard.to_string [integer return string];
  constant e : string := of_integer(5);
end package;
