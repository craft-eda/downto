-- The type a context requires of a record element does not tell apart the
-- interpretations of a prefix whose types all have the element with that
-- type (LRM 8.3): the name is ambiguous (12.5), reported at the call that
-- has the interpretations, through any links between them. An element only
-- one of the types has, or has with the required type, chooses the call.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   {{[0-9.]+}} g.s(1) : std.standard.character index
-- CHECK-NEXT:   {{[0-9.]+}} g.s : deferred (context)
-- CHECK-NEXT:   {{[0-9.]+}} g : error
-- CHECK:   {{[0-9.]+}} g.t : std.standard.integer element t
-- CHECK-NEXT:   {{[0-9.]+}} g : work.p.r2 via work.p.g[2]
-- CHECK:   {{[0-9.]+}} g.u : std.standard.real element u
-- CHECK-NEXT:   {{[0-9.]+}} g : work.p.r1 via work.p.g[1]
-- CHECK: error[DT0305]: ambiguous name g: 2 interpretations fit: work.p.g[1] [return r1]; work.p.g[2] [return r2]
-- CHECK: error[DT0305]: ambiguous name g: 2 interpretations fit
-- CHECK: error[DT0305]: ambiguous function ga: 2 interpretations fit: work.p.ga[1] [integer return v1]; work.p.ga[2] [integer return v2]
-- CHECK: error[DT0305]: ambiguous name g: 2 interpretations fit
-- CHECK-NOT: error[DT03
-- FILE: t.vhd
package p is
  type r1 is record
    s : string(1 to 3);
    u : real;
  end record;
  type r2 is record
    s : string(1 to 3);
    t : integer;
    u : integer;
  end record;
  type v1 is array (0 to 1) of r1;
  type v2 is array (0 to 1) of r2;
  function g return r1;
  function g return r2;
  function ga(n : integer) return v1;
  function ga(n : integer) return v2;
  constant m : character := g.s(1);
  constant w : string := g.s;
  constant n : character := ga(1)(0).s(1);
  constant l : integer := g.s'length;
  constant t : integer := g.t;
  constant u : real := g.u;
end package;
