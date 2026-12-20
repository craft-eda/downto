-- When a use clause makes both an implicit operation and an explicit
-- homograph of it potentially visible, only the explicit one becomes
-- directly visible (LRM 12.4).
-- RUN: downto types --unit work.q --overloads = t.vhd | FileCheck %s
-- CHECK: constant work.q.x : work.p.t
-- CHECK: hidden implicit "=" of work.p.t [work.p.t, work.p.t return std.standard.boolean] by work.p."="
-- CHECK: visible work.p."=" [work.p.t, work.p.t return std.standard.boolean]
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
  function "=" (a, b : t) return boolean;
end;
use work.p.all;
package q is
  constant x : t := 1;
  constant same : boolean := x = x;
end;
