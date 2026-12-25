-- The function f declares the package instance q with an actual that names the
-- constant z of f, which is not static: it reads a deferred constant. While the
-- library package u is elaborated its call of f gives q no value from z, and the
-- read is DT0470; elaborated in the architecture, the same call does: d = 5 + 1 +
-- 2 = 8 (LRM 14.2, 14.6).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   constant d : natural = 8
-- CHECK-NEXT: t.vhd:497..506: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f (in package @work.u)
-- CHECK-NEXT: t.vhd:419..422: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package zz is
  constant o : natural;
end package;
package body zz is
  constant o : natural := 5;
end package body;
package g is
  generic (w : natural);
  constant k : natural := w + 2;
end package;
package lp is
  function f return natural;
end package;
package body lp is
  function f return natural is
    constant z : natural := work.zz.o + 1;
    package q is new work.g generic map (w => z);
  begin
    return q.k;
  end function;
end package body;
package u is
  constant c : natural := work.lp.f;
end package;
entity top is
end entity;
architecture a of top is
  constant c : natural := work.u.c;
  constant d : natural := work.lp.f;
begin
end architecture;
