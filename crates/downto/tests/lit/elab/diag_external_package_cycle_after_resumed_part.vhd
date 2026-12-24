-- The library packages wait for each other through their bodies, and a
-- part started for a need found ahead in a function is later taken up for
-- a need that is not. Once taken up so, it counts as a part already
-- started, and a cycle that sets it aside again does not count it as one
-- not started: the body of pk3 gives up its call of pk1.f0 (DT0413, LRM
-- 14.2, 14.4.2.1) and its read of pk1.c2 (DT0468, LRM 4.8), where the
-- body of pk1 would otherwise give up its call of pk3.f1. The use of c1
-- in its own full declaration is DT0213 (LRM 4.8).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r0_f0 : ?
-- CHECK-NEXT: t.vhd:474..485: warning[DT0468]: the deferred constant c1 is read before its full declaration, in the body of package pk3, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2), in the call of f0 (in package @work.pk2)
-- CHECK-NEXT: t.vhd:876..887: note: reported here
-- CHECK-NEXT: t.vhd:601..612: error[DT0413]: f0 is called before its body is elaborated: the body is in the body of package pk1, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.pk3)
-- CHECK-NEXT: t.vhd:761..763: error[DT0213]: c1 is used before its declaration
-- CHECK-NEXT: t.vhd:1364..1375: error[DT0413]: f0 is called before its body is elaborated: the body is in the body of package pk1, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.pk3)
-- CHECK-NEXT: t.vhd:1597..1608: warning[DT0468]: the deferred constant c2 is read before its full declaration, in the body of package pk1, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.pk3)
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
  function f0 return integer;
  constant c1 : integer;
end package;
package pk1 is
  constant ext : integer := << constant .top.u.c : integer >>;
  function f0 return integer;
  constant c2 : integer;
end package;
package pk2 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c1 : integer := 7 + work.pk0.f0;
  function f0 return integer;
end package;
package pk3 is
  constant c1 : integer;
  constant c2 : integer := 7 + work.pk1.f0 + work.pk2.f0;
  function f1 return integer;
  constant c4 : integer;
end package;
package body pk0 is
  constant c1 : integer := 7 + work.pk2.c1 + c1;
  function f0 return integer is
    variable s : integer := 3;
  begin
    s := s + work.pk1.ext;
    s := s + work.pk3.c1;
    return s;
  end function;
end package body;
package body pk1 is
  constant c1 : integer := 4 + work.pk3.f1 + work.pk3.c1;
  constant c2 : integer := 7 + work.pk2.ext;
  function f0 return integer is
    variable s : integer := 2;
  begin
    s := s + work.pk0.c1;
    return s;
  end function;
end package body;
package body pk2 is
  function f0 return integer is
  begin
    return 1;
  end function;
end package body;
package body pk3 is
  constant c1 : integer := 0 + work.pk1.f0;
  function f1 return integer is
    constant l1 : integer := c4;
  begin
    return l1;
  end function;
  function f0 return integer is
  begin
    return 1;
  end function;
  constant c4 : integer := 7 + work.pk1.ext + work.pk1.c2;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r0_f0 : integer := work.pk0.f0;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
