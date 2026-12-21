-- An open actual specifies nothing (LRM 6.5.6.2): it is an error for a
-- generic type and for a generic subprogram without a default, and it
-- leaves a generic constant its default. NVC rejects t => open while
-- parsing and f => open as unassociated; GHDL 6.1.0 crashes on both.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 189..190 t : error
-- CHECK-NEXT: 205..207 id : deferred (association)
-- CHECK-NEXT: 339..340 f : error
-- CHECK-NEXT: t.vhd:189..190: error[DT0351]: generic t has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:339..340: error[DT0351]: generic f has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t; K : natural := 1; function f(x : t) return t);
end package;
package u is
  function id(x : integer) return integer;
  package a is new work.gp generic map (t => open, f => id);
  package b is new work.gp generic map (t => integer, K => open, f => id);
  package c is new work.gp generic map (t => integer, f => open);
end package;
