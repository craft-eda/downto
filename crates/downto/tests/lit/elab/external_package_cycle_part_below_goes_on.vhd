-- The body of pk0 waits at c3 for the external constant of pk3, whose c3
-- calls pk1.f0 and reads pk0.c3. The body of pk1, elaborated for f0, goes
-- on to c2, which reads pk3.c3, a declaration in progress. By then pk3.ext
-- is elaborated, so the body of pk0, below the parts that wait for each
-- other, can go on: those parts are set aside, pk0.c3 is 17, and pk3.c3
-- is 32, with no read given up. The 32 comes from the order of decision
-- 0045, which elaborates library packages declaration by declaration and
-- pauses a part at a declaration that needs another part. Whole units in
-- the order of the standard (LRM 14.2, 14.4.2.9), each declarative part in
-- order (14.4.1), do not give it: the declaration of pk3 calls pk1.f0,
-- which needs the body of pk1 (14.4.2.1), and that body reads pk3.c3,
-- while the body of pk0 reads pk3.ext and pk3 reads the deferred pk0.c3
-- (4.8), so every order of whole units reads or calls something before it
-- is elaborated.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r0_f1 : integer = 7
-- CHECK-NEXT:     constant r3_c3 : integer = 32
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
  function f1 return integer;
  constant c3 : integer;
end package;
package pk1 is
  constant ext : integer := << constant .top.u.c : integer >>;
  function f0 return integer;
end package;
package pk3 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c3 : integer := 9 + work.pk1.f0 + work.pk0.c3;
end package;
package body pk0 is
  constant c3 : integer := 9 + work.pk1.ext + work.pk3.ext;
  function f1 return integer is
    variable s : integer := 7;
  begin
    return s;
  end function;
end package body;
package body pk1 is
  function f0 return integer is
    variable s : integer := 6;
  begin
    return s;
  end function;
  constant c2 : integer := 8 + work.pk3.c3;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r0_f1 : integer := work.pk0.f1;
  constant r3_c3 : integer := work.pk3.c3;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
