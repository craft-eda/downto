-- A type mark in the signature of a subprogram instantiation does not denote
-- the generic type of a subprogram that a homograph hides there: the use
-- clause does not make work.p.f visible beside the f of its profile (LRM
-- 12.3 r, 12.4 a).
-- RUN: downto bind t.vhd | FileCheck %s
-- CHECK: f -> overloaded(2)
-- CHECK-NEXT: t -> work.u.t@type
-- FILE: t.vhd
package p is
  function f generic (type t) parameter (x : bit) return integer;
  function k generic (type s) parameter (x : bit) return integer;
end package;
use work.p.all;
package u is
  type t is (a, b);
  function f (x : bit) return integer;
  function f generic (n : integer) parameter (x : t) return integer;
  function g is new f [t return integer] generic map (3);
  constant c : integer := g(a);
end package;
