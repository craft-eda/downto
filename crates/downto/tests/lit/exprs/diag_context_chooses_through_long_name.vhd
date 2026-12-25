-- The context of a name chooses the interpretation of its innermost prefix
-- through every prefix between them (LRM 12.5): f is the function whose
-- result has elements of the type required, for k and for n. The
-- interpretations of g and of h give a name of one type each, so no
-- context tells them apart: each name is ambiguous (12.5), and is reported
-- at g and at h, which have the interpretations.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   477..492 f(1)(1 to 3)(2) : std.standard.character index
-- CHECK-NEXT:   477..489 f(1)(1 to 3) : std.standard.string slice
-- CHECK-NEXT:   477..481 f(1) : std.standard.string via work.p.f[1]
-- CHECK:   520..543 f(1)(1 to 3)(1 to 2)(2) : std.standard.integer index
-- CHECK-NEXT:   520..540 f(1)(1 to 3)(1 to 2) : work.p.iv slice
-- CHECK-NEXT:   520..532 f(1)(1 to 3) : work.p.iv slice
-- CHECK-NEXT:   520..524 f(1) : work.p.iv via work.p.f[2]
-- CHECK:   573..587 g.s(1 to 2)(1) : std.standard.character index
-- CHECK-NEXT:   573..584 g.s(1 to 2) : std.standard.string slice
-- CHECK-NEXT:   573..576 g.s : deferred (context)
-- CHECK-NEXT:   573..574 g : error
-- CHECK:   682..700 h.all.s(1 to 2)(1) : std.standard.character index
-- CHECK-NEXT:   682..697 h.all.s(1 to 2) : std.standard.string slice
-- CHECK-NEXT:   682..689 h.all.s : std.standard.string element s
-- CHECK-NEXT:   682..687 h.all : deferred (context)
-- CHECK-NEXT:   682..683 h : error
-- CHECK:   711..721 h.all.s(1) : std.standard.character index
-- CHECK-NEXT:   711..718 h.all.s : std.standard.string element s
-- CHECK-NEXT:   711..716 h.all : deferred (context)
-- CHECK-NEXT:   711..712 h : error
-- CHECK-NOT: via work.p.g
-- CHECK-NOT: via work.p.h
-- CHECK-NOT: DT0302
-- CHECK: t.vhd:573..574: error[DT0305]: ambiguous name g: 2 interpretations fit: work.p.g[1] [return r1]; work.p.g[2] [return r2]
-- CHECK: t.vhd:682..683: error[DT0305]: ambiguous name h: 2 interpretations fit: work.p.h[1] [return a1]; work.p.h[2] [return a2]
-- CHECK: t.vhd:711..712: error[DT0305]: ambiguous name h: 2 interpretations fit
-- FILE: t.vhd
package p is
  type iv is array (natural range <>) of integer;
  function f(x : integer) return string;
  function f(x : integer) return iv;
  type r1 is record
    v : integer;
    s : string(1 to 3);
  end record;
  type r2 is record
    v : integer;
    s : string(1 to 3);
  end record;
  type a1 is access r1;
  type a2 is access r1;
  function g return r1;
  function g return r2;
  impure function h return a1;
  impure function h return a2;
  constant k : character := f(1)(1 to 3)(2);
  constant n : integer := f(1)(1 to 3)(1 to 2)(2);
  constant m : character := g.s(1 to 2)(1);
end package;
package body p is
  procedure q is
    variable c : character;
  begin
    c := h.all.s(1 to 2)(1);
    c := h.all.s(1);
  end procedure;
end package body;
