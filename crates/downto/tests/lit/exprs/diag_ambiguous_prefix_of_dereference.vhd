-- A statement and a declaration are complete contexts, legal only with one
-- interpretation of each constituent (LRM 12.5). Where several calls that
-- are the prefix of .all give access values that designate the required
-- type (8.3), the name is ambiguous, and it is reported at the call that has
-- the interpretations, naming them; an implicit dereference is the same.
-- The type of the object chooses for k.all, whose functions designate
-- different types.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   {{[0-9.]+}} h.all : deferred (context)
-- CHECK-NEXT:   {{[0-9.]+}} h : error
-- CHECK:   {{[0-9.]+}} k.all : work.p.r1 dereference
-- CHECK-NEXT:   {{[0-9.]+}} k : work.p.a1 via work.e(a).process#1.k[1]
-- CHECK-NOT: DT0302
-- CHECK: t.vhd:786..787: error[DT0305]: ambiguous name h: 2 interpretations fit: work.e(a).process#1.h[1] [return a1]; work.e(a).process#1.h[2] [return a2]
-- CHECK: t.vhd:807..808: error[DT0305]: ambiguous name h: 2 interpretations fit: work.e(a).process#1.h[1] [return a1]; work.e(a).process#1.h[2] [return a2]
-- CHECK: t.vhd:824..825: error[DT0305]: ambiguous name h: 2 interpretations fit: work.e(a).process#1.h[1] [return a1]; work.e(a).process#1.h[2] [return a2]
-- CHECK: t.vhd:856..860: error[DT0305]: ambiguous function k: 2 interpretations fit: work.e(a).process#1.k[3] [integer return a1]; work.e(a).process#1.k[4] [integer return a2]
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type r1 is record
    s : string(1 to 3);
  end record;
  type r2 is record
    t : integer;
  end record;
  type a1 is access r1;
  type a2 is access r1;
  type b2 is access r2;
end package;
use work.p.all;
entity e is end entity;
architecture a of e is
begin
  process
    impure function h return a1 is begin return null; end function;
    impure function h return a2 is begin return null; end function;
    impure function k return a1 is begin return null; end function;
    impure function k return b2 is begin return null; end function;
    impure function k(n : integer) return a1 is begin return null; end function;
    impure function k(n : integer) return a2 is begin return null; end function;
    variable c : character;
    variable x : r1;
  begin
    c := h.all.s(1);
    c := h.s(1);
    x := h.all;
    x := k.all;
    c := k(1).all.s(1);
    wait;
  end process;
end architecture;
