-- RUN: downto types --overloads to_string t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK: type work.p.t : enumeration (a, b)
-- CHECK: implicit "=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "/=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "<" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit "<=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit ">" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit ">=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK: implicit minimum [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit maximum [work.p.t, work.p.t return work.p.t]
-- CHECK: implicit to_string [work.p.t return std.standard.string]
-- CHECK: literal work.p.a : work.p.t
-- CHECK: literal work.p.b : work.p.t
-- CHECK: function work.p.to_string : [work.p.t return std.standard.string]
-- CHECK: parameter work.p.to_string.x : work.p.t
-- CHECK: hidden implicit to_string of work.p.t [work.p.t return std.standard.string] by work.p.to_string
-- CHECK: visible work.p.to_string [work.p.t return std.standard.string]
-- FILE: t.vhd
package p is
  type t is (a, b);
  function to_string(x : t) return string;
end;
