-- The design of diag_external_package_bodies_call_cycle, with the call of
-- p1's constant replaced by a chain of 5 operands of a "+" declared in p2,
-- whose body p2's elaboration has not reached: each call evaluates the call
-- before it as its left operand (LRM 9.1, 9.3.4), so the outermost call is
-- the one that waits for p2 and is reported, once, as for a single call
-- (LRM 14.2, 14.4.2.1). Elaboration ends; the chain is not asked for the
-- body of "+" again for each of its calls.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 6
-- CHECK-NEXT: t.vhd:492..519: error[DT0413]: "+" is called before its body is elaborated: the body is in the body of package p2, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.p1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p1 is
  function f return integer;
  constant k : integer;
end package;
package p2 is
  type t is range 0 to 100000;
  function "+"(l, r : t) return t;
  constant one : t := 1;
  constant m : integer;
end package;
use work.p2.all;
package body p1 is
  constant base : integer := << constant .top.u.c : integer >>;
  constant k : integer := integer(one + one + one + one + one) + 1;
  function f return integer is
  begin
    return base;
  end function;
end package body;
package body p2 is
  constant base : integer := << constant .top.u.c : integer >> * 10;
  constant m : integer := work.p1.f + 2;
  function "+"(l, r : t) return t is
  begin
    return t(integer(l) + integer(r) + base);
  end function;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.k;
  constant r2 : integer := work.p2.m;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
