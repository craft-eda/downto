-- Under --strict, in an instance of a generic package, a declaration of
-- the package body that calls a subprogram instance declared in the
-- package (`FB` calls `fw`) runs before the end of the instance's body,
-- where the subprogram instance's body is (LRM 4.4, 4.9, 14.4.2.1): DT0907,
-- reported at the instantiation with a note at the call. So is a call of
-- `g3` in the package that declares it. A function of the body called
-- later (`late`) and a call from another package (`qf`) report nothing.
-- The values are those of the default mode.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gq package t.vhd
-- CHECK-NEXT: work.gq package body t.vhd
-- CHECK-NEXT:   constant work.gq(body).fb : deferred (generic)
-- CHECK-NEXT: work.q1 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.qb = 22
-- CHECK-NEXT:   constant work.u.ql = 23
-- CHECK-NEXT:   constant work.u.qf = 21
-- CHECK-NEXT:   constant work.u.qc = 14
-- CHECK-NEXT: t.vhd:579..586: error[DT0907]: fw is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NEXT: t.vhd:419..424: note: reported here
-- CHECK-NEXT: t.vhd:826..831: error[DT0907]: g3 is called before its body is elaborated: the body of an instance declared in a package is at the end of that package's body
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gq is
  generic (constant W : integer := 4);
  function f generic (constant k : integer) parameter (x : integer) return integer;
  function fw is new f generic map (k => W);
  function fbv return integer;
  function late return integer;
end;
package body gq is
  function f generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k + W;
  end;
  constant FB : integer := fw(2);
  function fbv return integer is
  begin
    return FB;
  end;
  function late return integer is
  begin
    return fw(3);
  end;
end;
package q1 is new work.gq generic map (W => 10);
package u is
  constant qb : integer := work.q1.fbv;
  constant ql : integer := work.q1.late;
  constant qf : integer := work.q1.fw(1);
  function g3 is new work.q1.f generic map (k => 3);
  constant qc : integer := g3(1);
end;
