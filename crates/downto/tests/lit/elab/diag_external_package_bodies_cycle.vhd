-- Three library packages whose bodies read each other's deferred constants
-- around a ring: each body waits for the body whose deferred constant it
-- reads (LRM 4.8, 14.2), and the last read reaches the body that waits
-- first, before its full declaration is elaborated, which the text leaves
-- undefined. One warning at that read, DT0468; the read and what depends
-- on it have no value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : ?
-- CHECK-NEXT:     constant r3 : ?
-- CHECK-NEXT: t.vhd:396..405: warning[DT0468]: the deferred constant d is read before the body of package p2, which holds its full declaration, is elaborated: the elaboration of that body waits for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.p1)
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
  constant c1 : integer := << constant .top.u.c : integer >>;
  constant d : integer;
end package;
package p2 is
  constant d : integer;
end package;
package p3 is
  constant d : integer;
end package;
package body p1 is
  constant d : integer := work.p2.d + 1;
end package body;
package body p2 is
  constant d : integer := work.p3.d * 10;
end package body;
package body p3 is
  constant d : integer := work.p1.d + 100;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.d;
  constant r2 : integer := work.p2.d;
  constant r3 : integer := work.p3.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
