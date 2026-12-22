-- Under --strict, the early call of the subprogram instance `fw`, whose
-- uninstantiated body is in the body of the same package, is DT0907, as
-- the generic-mapped body is at the end of the package body (LRM 4.4,
-- 14.4.2.1, 14.4.2.2). In the instance `q1` of the generic package `gq`
-- it is reported once, at the instantiation with a note at the call, and
-- not in `gq` itself. The values are those of the default mode.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c1 package t.vhd
-- CHECK-NEXT:   constant work.c1.y1 = 11
-- CHECK-NEXT: work.fns package t.vhd
-- CHECK-NEXT:   constant work.fns.e = 11
-- CHECK-NEXT: work.fns package body t.vhd
-- CHECK-NEXT: work.gq package t.vhd
-- CHECK-NEXT:   constant work.gq.e : deferred (generic)
-- CHECK-NEXT: work.gq package body t.vhd
-- CHECK-NEXT: work.q1 package instance t.vhd
-- CHECK-NEXT: t.vhd:171..176: error[DT0907]: fw is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:691..698: error[DT0907]: fw is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:524..529: note: reported here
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
