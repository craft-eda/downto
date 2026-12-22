-- Under --strict, an early call of a subprogram instance in the default of
-- a parameter is DT0907, reported at the call that takes the default
-- (`dflt` in `viadefault`), with a note at the call in the default, which
-- is evaluated where the subprogram is declared (LRM 6.5.6.2, 4.4,
-- 14.4.2.1). The values are those of the default mode.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.a1 package t.vhd
-- CHECK-NEXT: work.a1 package body t.vhd
-- CHECK-NEXT:   constant work.a1(body).pad = 1
-- CHECK-NEXT:   constant work.a1(body).viadefault = 3
-- CHECK-NEXT: work.gen package t.vhd
-- CHECK-NEXT: work.gen package body t.vhd
-- CHECK-NEXT: t.vhd:555..559: error[DT0907]: add3 is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body, in the call of dflt
-- CHECK-NEXT: t.vhd:361..368: note: reported here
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
