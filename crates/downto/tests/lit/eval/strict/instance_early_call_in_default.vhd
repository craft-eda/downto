-- A default of a parameter that calls a subprogram instance declared in
-- the package (`add3(0)`), used by a call in the package body before its
-- end (`viadefault`), runs the instance's body before it is elaborated
-- (LRM 4.4, 14.4.2.1). By default it is evaluated with no diagnostic
-- (DT0907 under --strict).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.a1 package t.vhd
-- CHECK-NEXT: work.a1 package body t.vhd
-- CHECK-NEXT:   constant work.a1(body).pad = 1
-- CHECK-NEXT:   constant work.a1(body).viadefault = 3
-- CHECK-NEXT: work.gen package t.vhd
-- CHECK-NEXT: work.gen package body t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gen is
  function addn generic (constant k : integer) parameter (x : integer) return integer;
end;
package body gen is
  function addn generic (constant k : integer) parameter (x : integer) return integer is
  begin return x + k; end;
end;
use work.gen.all;
package a1 is
  function add3 is new addn generic map (k => 3);
  function dflt(x : integer := add3(0)) return integer;
end;
package body a1 is
  function dflt(x : integer := add3(0)) return integer is begin return x; end;
  constant pad : integer := 1;
  constant viadefault : integer := dflt;
end;
