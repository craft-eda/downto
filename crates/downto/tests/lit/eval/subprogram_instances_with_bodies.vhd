-- A generic subprogram declared in a package and given its body in the
-- package body repeats its generic list there (LRM 4.10); a call of an
-- instance runs that body with the instance's generics (LRM 4.4): a
-- generic type denotes its actual (`maxi`, `maxr`, `swi`), a box default
-- the subprogram visible at the instantiation, and a generic constant its
-- actual (`add2`, `add3`, `add5`). Instances in the package itself, in its
-- body, in another package and in an architecture all evaluate. In a
-- generic package, the body also reads the generics of the package
-- instance it is seen through (LRM 4.9): `fw` in `q1`, whose actual is
-- `W`, and `g3`, an instance of `f` named through `q1`. The calls of `add3`
-- and `g3` in `u`, and of `fw` and `swi` in the body of `gq`, run before
-- the end of the package body where those instances' bodies are (LRM 4.4,
-- 14.4.2.1); they are evaluated by default and are DT0907 under --strict
-- (`strict/diag_strict_instance_early_call`). NVC 1.23.1 gives
-- 9, 13, 6 and 1.5, gives 16 for `qb`, reading 0 for the generic of `fw`,
-- and stops at elaboration of `g3`; GHDL 6.1.0 fails an internal
-- assertion on the instantiation of such a subprogram.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(ar) architecture t.vhd
-- CHECK-NEXT:   constant work.e(ar).c = 6
-- CHECK-NEXT:   constant work.e(ar).d = 1.5
-- CHECK-NEXT: work.fns package t.vhd
-- CHECK-NEXT: work.fns package body t.vhd
-- CHECK-NEXT:   constant work.fns(body).e2 = 3
-- CHECK-NEXT: work.gq package t.vhd
-- CHECK-NEXT: work.gq package body t.vhd
-- CHECK-NEXT:   constant work.gq(body).fb : deferred (generic)
-- CHECK-NEXT: work.q1 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.a = 9
-- CHECK-NEXT:   constant work.u.b = 13
-- CHECK-NEXT:   constant work.u.qb = 26
-- CHECK-NEXT:   constant work.u.qc = 14
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package fns is
  function maxg generic (type T; function ">"(a, b : T) return boolean is <>) parameter (a, b : T) return T;
  function maxi is new maxg generic map (T => integer);
  function addn generic (constant k : integer) parameter (x : integer) return integer;
end;
package body fns is
  function maxg generic (type T; function ">"(a, b : T) return boolean is <>) parameter (a, b : T) return T is
  begin
    if a > b then
      return a;
    else
      return b;
    end if;
  end;
  function addn generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k;
  end;
  function add2 is new addn generic map (k => 2);
  constant e2 : integer := add2(1);
end;
package gq is
  generic (constant W : integer := 4);
  function f generic (constant k : integer) parameter (x : integer) return integer;
  function fw is new f generic map (k => W);
  function sw generic (type T; function "+"(a, b : T) return T is <>) parameter (a, b : T) return T;
  function swi is new sw generic map (T => integer);
  function fbv return integer;
end;
package body gq is
  function f generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k + W;
  end;
  function sw generic (type T; function "+"(a, b : T) return T is <>) parameter (a, b : T) return T is
    variable r : T;
  begin
    r := a + b;
    return r + a;
  end;
  constant FB : integer := fw(2) + swi(1, 2);
  function fbv return integer is
  begin
    return FB;
  end;
end;
package q1 is new work.gq generic map (W => 10);
use work.fns.all;
package u is
  constant a : integer := maxi(3, 9);
  function add3 is new addn generic map (k => 3);
  constant b : integer := add3(10);
  constant qb : integer := work.q1.fbv;
  function g3 is new work.q1.f generic map (k => 3);
  constant qc : integer := g3(1);
end;
use work.fns.all;
entity e is end;
architecture ar of e is
  function add5 is new addn generic map (k => 5);
  function maxr is new work.fns.maxg generic map (T => real);
  constant c : integer := add5(1);
  constant d : real := maxr(1.5, -2.0);
begin
end;
