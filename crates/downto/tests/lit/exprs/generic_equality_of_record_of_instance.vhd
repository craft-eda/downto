-- Instance b declares its own rec_t, whose = takes b.rec_t; t's takes
-- a.rec_t (LRM 6.5.3, 4.9). r1 is a b.rec_t, so the call is legal.
-- NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 261..276 (f => (f => 1)) : work.b.rec_t
-- CHECK-NEXT: 262..263 f : deferred (aggregate)
-- CHECK-NEXT: 267..275 (f => 1) : deferred (aggregate)
-- CHECK-NEXT: 268..269 f : deferred (aggregate)
-- CHECK-NEXT: 273..274 1 : deferred (aggregate)
-- CHECK-NEXT: 305..323 work.b."="(r1, r1) : std.standard.boolean via implicit "=" [work.b.rec_t, work.b.rec_t] of work.b.rec_t
-- CHECK-NEXT: 316..318 r1 : work.b.rec_t
-- CHECK-NEXT: 320..322 r1 : work.b.rec_t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package ga is
  generic (type t);
  type rec_t is record f : t; end record;
end package;
package a is new work.ga generic map (t => integer);
use work.a.all;
package b is new work.ga generic map (t => work.a.rec_t);
package u is
  constant r1 : work.b.rec_t := (f => (f => 1));
  constant c2 : boolean := work.b."="(r1, r1);
end package;
