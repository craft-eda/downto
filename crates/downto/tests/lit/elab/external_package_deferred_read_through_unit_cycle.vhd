-- The units of the library packages depend on each other: pk3 reads the
-- deferred constant c3 of pk2, pk2 reads pk1, pk1 calls f1 in the body of
-- pk0, and f1 reads pk3. Typing gives the full declaration of c3 in the
-- body of pk2 no value, so the declaration of pk3 waits for that body
-- and reads the value its elaboration gives, 10 (LRM 4.8, 14.2). Started
-- first, pk3 waits at c3 while pk1 calls f1, which reads c2 of pk3: the
-- parts above pk2 are set aside, and every value follows the order of
-- the declarations each one reads.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r3_c3 : integer = 14
-- CHECK-NEXT:     constant r3_c2 : integer = 4
-- CHECK-NEXT:     constant r0 : integer = 4
-- CHECK-NEXT:     constant r1 : integer = 9
-- CHECK-NEXT:     constant r2 : integer = 10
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
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c2 : integer := 1 + work.pk0.f1;
  constant c3 : integer;
end package;
package pk2 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c2 : integer := 6 + work.pk1.ext;
  constant c3 : integer;
end package;
package pk3 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c3 : integer := 4 + work.pk2.c3;
  constant c2 : integer := 4;
end package;
package body pk0 is
  function f1 return integer is
    constant l0 : integer := work.pk3.c2;
    constant l1 : integer := 2;
  begin
    return 2 + l0 + l1;
  end function;
end package body;
package body pk1 is
  constant c3 : integer := 2;
end package body;
package body pk2 is
  constant c3 : integer := 0 + c2;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r3_c3 : integer := work.pk3.c3;
  constant r3_c2 : integer := work.pk3.c2;
  constant r0 : integer := work.pk0.ext;
  constant r1 : integer := work.pk1.c2;
  constant r2 : integer := work.pk2.c3;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
