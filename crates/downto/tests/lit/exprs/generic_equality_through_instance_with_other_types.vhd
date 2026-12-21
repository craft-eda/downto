-- The generic package also declares arr and rec, whose = and /= join
-- those of t; through i1, t is INTEGER (LRM 6.5.3), so work.i1."=" and
-- the /= a use clause makes visible take integers, and rec's take
-- records. NVC 1.23.1 accepts it; GHDL 6.1.0 does not substitute t and
-- rejects the selected call.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 242..243 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 271..272 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 297..305 (f => 1) : work.i1.rec
-- CHECK-NEXT: 298..299 f : deferred (aggregate)
-- CHECK-NEXT: 303..304 1 : deferred (aggregate)
-- CHECK-NEXT: 330..338 (f => 2) : work.i1.rec
-- CHECK-NEXT: 331..332 f : deferred (aggregate)
-- CHECK-NEXT: 336..337 2 : deferred (aggregate)
-- CHECK-NEXT: 367..373 a /= b : std.standard.boolean via implicit "/=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 367..368 a : std.standard.integer
-- CHECK-NEXT: 372..373 b : std.standard.integer
-- CHECK-NEXT: 402..410 r1 /= r2 : std.standard.boolean via implicit "/=" [work.i1.rec, work.i1.rec] of work.i1.rec
-- CHECK-NEXT: 402..404 r1 : work.i1.rec
-- CHECK-NEXT: 408..410 r2 : work.i1.rec
-- CHECK-NEXT: 439..479 work.i1."="(1, 2) and work.i1."/="(a, b) : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 439..456 work.i1."="(1, 2) : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 451..452 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 454..455 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 461..479 work.i1."/="(a, b) : std.standard.boolean via implicit "/=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 474..475 a : std.standard.integer
-- CHECK-NEXT: 477..478 b : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t);
  type arr is array (natural range <>) of t;
  type rec is record f : t; end record;
end package;
package i1 is new work.gp generic map (t => integer);
use work.i1.all;
package u is
  constant a : integer := 1;
  constant b : integer := 2;
  constant r1 : rec := (f => 1);
  constant r2 : rec := (f => 2);
  constant q1 : boolean := a /= b;
  constant q2 : boolean := r1 /= r2;
  constant q3 : boolean := work.i1."="(1, 2) and work.i1."/="(a, b);
end package;
