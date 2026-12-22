-- Under --strict, a call into the body of a subprogram instance or package
-- instance declared immediately in a package, made while that package or
-- its body is elaborated, is DT0907: the body is at the end of the
-- package's body (LRM 4.4, 4.9) and is elaborated there (LRM 14.4.2.2,
-- 14.4.2.9), after the call (LRM 14.4.2.1). The values are those of the
-- default mode. Calls from another package and from a function of the body
-- called later (`v`) report nothing.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fns package t.vhd
-- CHECK-NEXT: work.fns package body t.vhd
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT: work.host package t.vhd
-- CHECK-NEXT:   constant work.host.hb = 3
-- CHECK-NEXT: work.host2 package t.vhd
-- CHECK-NEXT: work.host2 package body t.vhd
-- CHECK-NEXT:   constant work.host2(body).hb = 3
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.b = 13
-- CHECK-NEXT: work.u2 package t.vhd
-- CHECK-NEXT: work.u2 package body t.vhd
-- CHECK-NEXT:   constant work.u2(body).c = 4
-- CHECK-NEXT: work.v package t.vhd
-- CHECK-NEXT:   constant work.v.a = 3
-- CHECK-NEXT:   constant work.v.d = 5
-- CHECK-NEXT:   constant work.v.e = 8
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0907]: bsv is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0907]: bsv is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0907]: add3 is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0907]: add3 is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4);
  function bsv return integer;
end;
package body gp is
  function bsv return integer is
  begin
    return W;
  end;
end;
package host is
  package inner is new work.gp generic map (W => 3);
  constant hb : integer := inner.bsv;
end;
package host2 is
  package inner is new work.gp generic map (W => 3);
  function g return integer;
end;
package body host2 is
  constant hb : integer := inner.bsv;
  function g return integer is
  begin
    return inner.bsv;
  end;
end;
package fns is
  function addn generic (constant k : integer) parameter (x : integer) return integer;
end;
package body fns is
  function addn generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k;
  end;
end;
use work.fns.all;
package u is
  function add3 is new addn generic map (k => 3);
  constant b : integer := add3(10);
end;
use work.fns.all;
package u2 is
  function add3 is new addn generic map (k => 3);
  function h return integer;
end;
package body u2 is
  constant c : integer := add3(1);
  function h return integer is
  begin
    return add3(2);
  end;
end;
package v is
  constant a : integer := work.host2.g;
  constant d : integer := work.u2.h;
  constant e : integer := work.u2.add3(5);
end;
