-- The body of a package instance declared immediately in a package is at
-- the end of that package's body (LRM 4.9), so a call of its subprograms
-- while the package (`host`) or its body (`host2`) is elaborated runs a
-- body not yet elaborated, an error (LRM 14.4.2.1, DT0413). A call from
-- another package, or from a function of the body called later, is not
-- (`a`, `b`). GHDL 6.1.0 warns at both early calls; NVC 1.23.1 accepts
-- them.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT: work.host package t.vhd
-- CHECK-NEXT:   constant work.host.hb : error
-- CHECK-NEXT: work.host2 package t.vhd
-- CHECK-NEXT: work.host2 package body t.vhd
-- CHECK-NEXT:   constant work.host2(body).hb : error
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.a = 3
-- CHECK-NEXT:   constant work.u.b = 3
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0413]: bsv is called before its body is elaborated: the body is in the body of the package being elaborated
-- CHECK-NEXT: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0413]: bsv is called before its body is elaborated: the body is in the body of the package being elaborated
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
package u is
  constant a : integer := work.host2.g;
  constant b : integer := work.host.inner.bsv;
end;
