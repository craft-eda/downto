-- The context of a name chooses the interpretation of its innermost prefix
-- through every prefix between them (LRM 12.5): f is the function whose
-- result has elements of the type required, for k and for n. The
-- interpretations of g and of h give a name of one type each, so no
-- context tells them apart, and none of them is chosen.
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
-- CHECK-NEXT:   573..574 g : deferred (context)
-- CHECK:   682..700 h.all.s(1 to 2)(1) : std.standard.character index
-- CHECK-NEXT:   682..697 h.all.s(1 to 2) : std.standard.string slice
-- CHECK-NEXT:   682..689 h.all.s : std.standard.string element s
-- CHECK-NEXT:   682..687 h.all : error
-- CHECK-NEXT:   682..683 h : deferred (context)
-- CHECK:   711..721 h.all.s(1) : std.standard.character index
-- CHECK-NEXT:   711..718 h.all.s : std.standard.string element s
-- CHECK-NEXT:   711..716 h.all : error
-- CHECK-NEXT:   711..712 h : deferred (context)
-- CHECK-NOT: via work.p.g
-- CHECK-NOT: via work.p.h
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
