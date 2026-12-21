-- The = of a generic type is that of its actual through an instance
-- nested in an instance (inner, e => t => REAL) and when the actual is
-- a record type of another instance (b, t => a.rec_t), and an alias of
-- a selected "=" denotes the substituted operation (LRM 6.5.3, 6.6.3).
-- NVC 1.23.1 accepts it, given the use clause it requires before b;
-- GHDL 6.1.0 does not substitute and rejects inner."=".
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 463..471 (f => 1) : work.a.rec_t
-- CHECK-NEXT: 464..465 f : deferred (aggregate)
-- CHECK-NEXT: 469..470 1 : deferred (aggregate)
-- CHECK-NEXT: 505..513 (f => 2) : work.a.rec_t
-- CHECK-NEXT: 506..507 f : deferred (aggregate)
-- CHECK-NEXT: 511..512 2 : deferred (aggregate)
-- CHECK-NEXT: 542..569 work.i1.inner."="(1.0, 2.0) : std.standard.boolean via implicit "=" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 560..563 1.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 565..568 2.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 598..616 work.b."="(r1, r2) : std.standard.boolean via implicit "=" [work.a.rec_t, work.a.rec_t] of work.a.rec_t
-- CHECK-NEXT: 609..611 r1 : work.a.rec_t
-- CHECK-NEXT: 613..615 r2 : work.a.rec_t
-- CHECK-NEXT: 645..691 work.b."/="(r1, r2) and work.i1."/="(1.5, 2.5) : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 645..664 work.b."/="(r1, r2) : std.standard.boolean via implicit "/=" [work.a.rec_t, work.a.rec_t] of work.a.rec_t
-- CHECK-NEXT: 657..659 r1 : work.a.rec_t
-- CHECK-NEXT: 661..663 r2 : work.a.rec_t
-- CHECK-NEXT: 669..691 work.i1."/="(1.5, 2.5) : std.standard.boolean via implicit "/=" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 682..685 1.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 687..690 2.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 774..786 eq(1.0, 1.0) : std.standard.boolean via implicit "=" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 777..780 1.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 782..785 1.0 : std.standard.real (from universal_real)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp2 is
  generic (type e);
end package;
package gp1 is
  generic (type t);
  package inner is new work.gp2 generic map (e => t);
end package;
package i1 is new work.gp1 generic map (t => real);
package ga is
  generic (type t);
  type rec_t is record f : t; end record;
end package;
package a is new work.ga generic map (t => integer);
use work.a.all;
package b is new work.ga generic map (t => work.a.rec_t);
package u is
  constant r1 : work.a.rec_t := (f => 1);
  constant r2 : work.a.rec_t := (f => 2);
  constant c1 : boolean := work.i1.inner."="(1.0, 2.0);
  constant c2 : boolean := work.b."="(r1, r2);
  constant c3 : boolean := work.b."/="(r1, r2) and work.i1."/="(1.5, 2.5);
  alias eq is work.i1."="[real, real return boolean];
  constant c4 : boolean := eq(1.0, 1.0);
end package;
