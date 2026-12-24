-- The constants c1 of pk0, c2 of pk3 and c2 of pk1 read each other
-- through the body of pk0, whose function f1 reads pk1.c2 in a local
-- constant. The body of pk1 is started for a need found ahead in f1, set
-- aside when it meets a cycle, and later taken up for a need that is not.
-- Once taken up so, it counts as a part already started: the cycle gives up
-- only the read of pk1.c2 in f1 (DT0468, LRM 4.8, 14.2), and the call of
-- pk3.f0 in the body of pk1 has its value. Counted as not started, the
-- body of pk1 would wait again and give up that call too (DT0413).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r0_f1 : ?
-- CHECK-NEXT: t.vhd:829..831: warning[DT0468]: the deferred constant c2 is read before its full declaration, in the body of package pk1, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2), in the call of f1 (in package @work.pk0)
-- CHECK-NEXT: t.vhd:741..752: note: reported here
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
  constant c1 : integer;
  function f1 return integer;
end package;
package pk1 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c1 : integer;
  constant c2 : integer;
end package;
package pk2 is
  constant c3 : integer;
  constant c1 : integer := 1;
end package;
package pk3 is
  function f0 return integer;
  constant c2 : integer := 0 + work.pk0.c1 + work.pk2.c1;
  constant c3 : integer := 2 + work.pk2.c3 + work.pk1.c1;
end package;
package body pk0 is
  function f1 return integer is
    constant l0 : integer := work.pk1.ext;
    constant l1 : integer := work.pk1.c2;
  begin
    return l0 + l1;
  end function;
  constant c1 : integer := 9 + f1;
end package body;
package body pk1 is
  constant c1 : integer := 4 + work.pk3.f0 + work.pk2.c1;
  constant c2 : integer := 7 + work.pk3.c2;
end package body;
package body pk2 is
  constant c3 : integer := 3;
end package body;
package body pk3 is
  function f0 return integer is
    variable s : integer := 6;
  begin
    s := s + work.pk1.ext;
    return s;
  end function;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r0_f1 : integer := work.pk0.f1;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
