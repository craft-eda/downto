-- An alias of the subprogram around the place denotes that subprogram (LRM
-- 6.6.1), so a name that selects from it is an expanded name (LRM 8.3) and can
-- be a type mark.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: s -> deferred(field)
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f (a : bit) return bit is
    subtype s is bit;
    alias g is f [bit return bit];
    variable v : g.s;
  begin
    return a;
  end function;
  procedure q (a : bit) is
    subtype s is bit;
    alias g is q [bit];
    variable v : g.s;
  begin
  end procedure;
begin
end architecture;
