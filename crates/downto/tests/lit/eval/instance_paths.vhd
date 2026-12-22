-- Within a generic-mapped package, a name that denotes the uninstantiated
-- package denotes the instance instead (LRM 4.9), so 'PATH_NAME and
-- 'INSTANCE_NAME of that name give the instance's package-based path
-- (LRM 16.2.5). A declaration whose value is built from such a name, in
-- the package (`S`, `I`) or in its body through a function (`BS`), has a
-- value per instance and none of its own (`generic`). An instance declared
-- in a package has the enclosing package in its path (`inner`); one in an
-- architecture has an instance-based path, known only after elaboration
-- (`attribute`). Outside the package and its body, its name denotes the
-- uninstantiated package itself (`z`). GHDL 6.1.0 gives these values for
-- `s1`, `s2`, `i1`, `i2`, `h1` and `z`, and the path of the uninstantiated
-- package for the others; NVC 1.23.1 gives the path of the uninstantiated
-- package throughout.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).as1 : deferred (attribute)
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   constant work.gp.s : deferred (generic)
-- CHECK-NEXT:   constant work.gp.i : deferred (generic)
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT:   constant work.gp(body).bs : deferred (generic)
-- CHECK-NEXT: work.host package t.vhd
-- CHECK-NEXT:   constant work.host.hs = ":work:host:inner:" (1 to 17)
-- CHECK-NEXT: work.p1 package instance t.vhd
-- CHECK-NEXT: work.p2 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.s1 = ":work:p1:" (1 to 9)
-- CHECK-NEXT:   constant work.u.s2 = ":work:p2:" (1 to 9)
-- CHECK-NEXT:   constant work.u.i1 = ":work:p1:" (1 to 9)
-- CHECK-NEXT:   constant work.u.i2 = ":work:p2:" (1 to 9)
-- CHECK-NEXT:   constant work.u.n1 = ":work:p1:" (1 to 9)
-- CHECK-NEXT:   constant work.u.n2 = ":work:p2:" (1 to 9)
-- CHECK-NEXT:   constant work.u.b1 = ":work:p1:" (1 to 9)
-- CHECK-NEXT:   constant work.u.b2 = ":work:p2:" (1 to 9)
-- CHECK-NEXT:   constant work.u.h1 = ":work:host:inner:" (1 to 17)
-- CHECK-NEXT:   constant work.u.h2 = ":work:host:inner:" (1 to 17)
-- CHECK-NEXT:   constant work.u.z = ":work:gp:" (1 to 9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4);
  constant S : string := gp'path_name;
  constant I : string := gp'instance_name;
  function name return string;
  function bsv return string;
end;
package body gp is
  function name return string is begin return gp'path_name; end;
  constant BS : string := name;
  function bsv return string is begin return BS; end;
end;
package p1 is new work.gp generic map (W => 1);
package p2 is new work.gp generic map (W => 2);
package host is
  package inner is new work.gp generic map (W => 3);
  constant hs : string := inner.S;
end;
package u is
  constant s1 : string := work.p1.S;
  constant s2 : string := work.p2.S;
  constant i1 : string := work.p1.I;
  constant i2 : string := work.p2.I;
  constant n1 : string := work.p1.name;
  constant n2 : string := work.p2.name;
  constant b1 : string := work.p1.bsv;
  constant b2 : string := work.p2.bsv;
  constant h1 : string := work.host.hs;
  constant h2 : string := work.host.inner.bsv;
  constant z : string := work.gp'path_name;
end;
entity e is end;
architecture a of e is
  package ai is new work.gp generic map (W => 5);
  constant as1 : string := ai.S;
begin
end;
