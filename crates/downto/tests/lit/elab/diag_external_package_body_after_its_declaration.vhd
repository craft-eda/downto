-- The declaration of pp reads the deferred constant of pq, whose body needs
-- nothing on a cycle; but the body of pq comes after its declaration
-- (LRM 14.2), which reads the deferred constant of ps, whose body reads a
-- declaration of pp, so the parts wait for each other. One DT0468 at the
-- read in pp, which the hierarchy uses first; the other parts then have
-- their values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 9
-- CHECK-NEXT:     constant r3 : integer = 8
-- CHECK-NEXT:     constant r4 : integer = 5
-- CHECK-NEXT: t.vhd:382..391: warning[DT0468]: the deferred constant d is read before its full declaration, in the body of package pq, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.pp)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package ps is
  constant d : integer;
end package;
package pq is
  constant k : integer := work.ps.d + 1;
  constant d : integer;
end package;
package pp is
  constant c1 : integer := << constant .top.u.c : integer >>;
  constant c2 : integer := work.pq.d + c1;
  constant c3 : integer := c1 + 3;
end package;
package body ps is
  constant d : integer := work.pp.c3 + 1;
end package body;
package body pq is
  constant d : integer := << constant .top.u.c : integer >> + 1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.pp.c2;
  constant r2 : integer := work.pq.k;
  constant r3 : integer := work.ps.d;
  constant r4 : integer := work.pq.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
