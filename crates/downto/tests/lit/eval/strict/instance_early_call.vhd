-- The body of a subprogram instance or package instance declared
-- immediately in a package is at the end of that package's body (LRM 4.4,
-- 4.9) and is elaborated there (LRM 14.4.2.2, 14.4.2.9), so a call into it
-- while the package (`hb` of `host`, `b` of `u`) or its body (`hb` of
-- `host2`, `c` of `u2`) is elaborated runs a body not yet elaborated
-- (LRM 14.4.2.1). By default such a call is evaluated, as designs commonly
-- write it, with no diagnostic; under --strict it is DT0907. Calls from
-- another package, and from a function of the body called later (`v`),
-- come after the body. GHDL 6.1.0 warns at the calls into package
-- instances and fails an internal assertion on the subprogram instances;
-- NVC 1.23.1 accepts all of them with the values here.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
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
