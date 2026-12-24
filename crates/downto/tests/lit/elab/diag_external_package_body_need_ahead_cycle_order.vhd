-- A function of a library package body divides by the deferred constant
-- of package q, zero once q is elaborated, then reads the deferred
-- constant of package t. The bodies of t and z read each other's deferred
-- constants, and the body of w reads that of z. The division fails
-- (DT0402) and ends the call, so t is not needed by it, and the cycle of
-- t and z is entered in the order the hierarchy uses the packages: at t,
-- whose read of z is reported (DT0468, LRM 4.8, 14.2).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : ?
-- CHECK-NEXT:     constant r3 : ?
-- CHECK-NEXT:     constant r4 : ?
-- CHECK-NEXT: t.vhd:717..718: error[DT0402]: division by zero, in the call of g (in package @work.p)
-- CHECK-NEXT: t.vhd:622..636: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:782..790: warning[DT0468]: the deferred constant d is read before its full declaration, in the body of package z, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.t)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p is
  constant pa : integer := << constant .top.u.c : integer >>;
  constant s : integer;
end package;
package q is
  constant b : integer;
end package;
package body q is
  constant b : integer := work.p.pa - 4;
end package body;
package t is
  constant d : integer;
end package;
package w is
  constant d : integer;
end package;
package z is
  constant d : integer;
end package;
package body p is
  function g return integer is
    variable v : integer := 0;
  begin
    v := 100 / work.q.b;
    v := v + work.t.d;
    return v;
  end function;
  constant s : integer := g;
end package body;
package body t is
  constant d : integer := work.z.d + work.p.pa;
end package body;
package body w is
  constant d : integer := work.z.d + work.p.pa;
end package body;
package body z is
  constant d : integer := work.t.d * work.p.pa;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.s;
  constant r2 : integer := work.t.d;
  constant r3 : integer := work.w.d;
  constant r4 : integer := work.z.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
