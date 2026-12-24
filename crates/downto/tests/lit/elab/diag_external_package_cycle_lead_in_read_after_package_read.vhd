-- The body of p0 reads p2.c at b, and p2.c calls p0.f, whose body comes
-- after b: the one cycle, whose call is given up and reported (DT0413,
-- LRM 14.4.2.1). p3.c reads the deferred p2.d, so p3 waits for the
-- elaboration of p2, but the full declaration of p2.d reads only p0.ext,
-- and no part on the cycle waits for p3: the read of p2.d is on no cycle
-- and keeps its value, so r3 is 9 (4.8, 14.2).
-- The reader reads p0 first.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r0 : integer = 2
-- CHECK-NEXT:     constant r3 : integer = 9
-- CHECK-NEXT: t.vhd:348..357: error[DT0413]: f is called before its body is elaborated: the body is in the body of package p0, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.p2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is generic (g : integer := 1); end entity;
architecture a of cell is constant c : integer := g; begin end architecture;
package p0 is
  constant ext : integer := << constant .top.u.c : integer >>;
  function f return integer;
  constant k : integer := 2;
end package;
package p2 is
  constant d : integer;
  constant c : integer := 3 + work.p0.f;
end package;
package p3 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c : integer := work.p2.d;
end package;
package body p0 is
  constant b : integer := work.p3.ext + work.p2.c;
  function f return integer is
  begin
    return 7 + ext;
  end function;
end package body;
package body p2 is
  constant d : integer := 5 + work.p0.ext;
end package body;
entity reader is end entity;
architecture a of reader is
  constant r0 : integer := work.p0.k;
  constant r3 : integer := work.p3.c;
begin end architecture;
entity top is end entity;
architecture rtl of top is begin u : entity work.cell generic map (g => 4); v : entity work.reader; end architecture;
