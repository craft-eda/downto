-- An explicit declaration of "=" for a type hides the implicit one with
-- the same profile in the same region (LRM 12.3).
-- RUN: downto types --overloads = t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK: type work.p.t : integer range 0 to 9
-- CHECK: implicit "=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "/=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "<" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "<=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit ">" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit ">=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit minimum [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit maximum [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit to_string [work.p.t return std.standard.string]
-- CHECK: implicit "+" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "-" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "+" [work.p.t return work.p.t]
-- CHECK: implicit "-" [work.p.t return work.p.t]
-- CHECK: implicit "abs" [work.p.t return work.p.t]
-- CHECK: implicit "*" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "/" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "mod" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "rem" [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit "**" [work.p.t, std.standard.integer return work.p.t]
-- CHECK: function work.p."=" : [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: parameter work.p."=".a : work.p.t
-- CHECK: parameter work.p."=".b : work.p.t
-- CHECK: hidden implicit "=" of work.p.t [work.p.t, work.p.t return std.standard.boolean] by work.p."="
-- CHECK: visible work.p."=" [work.p.t, work.p.t return std.standard.boolean]
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
  function "=" (a, b : t) return boolean;
end;
