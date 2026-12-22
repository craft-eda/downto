-- A subprogram instance declared immediately in a package runs as a
-- generic-mapped body at the end of the package body (LRM 4.4), also when
-- the body of its uninstantiated subprogram is in that same package body:
-- elaborating the uninstantiated body has no effect (LRM 14.4.2.2). So the
-- early call of `fw` in `fns` is the strict row DT0907, evaluated by
-- default with no diagnostic, and not DT0413. In the generic package `gq`,
-- which is not elaborated, nothing is reported, and through its instance
-- `q1` the call is evaluated too.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c1 package t.vhd
-- CHECK-NEXT:   constant work.c1.y1 = 11
-- CHECK-NEXT: work.fns package t.vhd
-- CHECK-NEXT:   constant work.fns.e = 11
-- CHECK-NEXT: work.fns package body t.vhd
-- CHECK-NEXT: work.gq package t.vhd
-- CHECK-NEXT:   constant work.gq.e : deferred (generic)
-- CHECK-NEXT: work.gq package body t.vhd
-- CHECK-NEXT: work.q1 package instance t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package fns is
  function f generic (constant k : integer) parameter (x : integer) return integer;
  function fw is new f generic map (k => 10);
  constant E : integer := fw(1);
end;
package body fns is
  function f generic (constant k : integer) parameter (x : integer) return integer is
  begin return x + k; end;
end;
package gq is
  generic (constant W : integer);
  function f generic (constant k : integer) parameter (x : integer) return integer;
  function fw is new f generic map (k => W);
  constant E : integer := fw(1);
end;
package body gq is
  function f generic (constant k : integer) parameter (x : integer) return integer is
  begin return x + k; end;
end;
package q1 is new work.gq generic map (W => 10);
package c1 is constant y1 : integer := work.q1.E; end;
