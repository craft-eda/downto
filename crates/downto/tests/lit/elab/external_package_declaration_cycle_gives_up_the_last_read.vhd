-- pk1.c1 calls pk0.f1, whose body reads pk3.c1, and pk3.c1 reads pk1.c2:
-- each declaration waits for a declaration of the other package, and no
-- part waits for a body or a deferred constant. The hierarchy reads pk3
-- first, so pk3 waits for pk1, whose read of pk3.c1 closes the cycle and
-- is given up and reported: r1_c1 has no value, and pk3.c1 is 5 + 7 = 12.
-- Whole units agree: pk1 comes before pk3, which reads it (LRM 14.2), so
-- in every such order the call in pk1.c1 reads pk3.c1 before it is
-- elaborated (14.4.1, 14.4.2.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r3_c1 : integer = 12
-- CHECK-NEXT:     constant r1_c1 : ?
-- CHECK-NEXT:     constant r1_c2 : integer = 7
-- CHECK-NEXT: t.vhd:303..314: warning[DT0917]: c1 is read before its declaration, in package pk3, is elaborated: the elaboration of that package waits, before it reaches the declaration, for the part that reads it, so the parts wait for each other and the read has no value (LRM 14.2, 14.4.1, 14.4.2.1), in the call of f1 (in package @work.pk1)
-- CHECK-NEXT: t.vhd:521..532: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package pk0 is
  constant ext : integer := << constant .top.u.c : integer >>;
  function f1 return integer;
end package;
package pk1 is
  constant c1 : integer := 4 + work.pk0.f1;
  constant c2 : integer := 3 + work.pk0.ext;
end package;
package pk3 is
  constant c1 : integer := 5 + work.pk1.c2;
end package;
package body pk0 is
  function f1 return integer is
  begin
    return 1 + work.pk3.c1;
  end function;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r3_c1 : integer := work.pk3.c1;
  constant r1_c1 : integer := work.pk1.c1;
  constant r1_c2 : integer := work.pk1.c2;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
