-- The declaration of pk2 calls pk1.f0 at c3, whose body comes after the
-- declaration of pk1; that declaration reads the deferred pk0.c1 at c2,
-- whose full declaration calls pk2.f0, whose body comes after the
-- declaration of pk2: the one cycle, whose call is given up and reported
-- (DT0413, LRM 14.4.2.1). pk3.c1 calls pk2.f0 and pk1.f1, so pk3 waits for
-- parts of the cycle, but no part on it waits for pk3: the call of pk1.f1
-- is on no cycle and keeps its value, so r3_c1 is 19 (14.2).
-- The reader reads pk3 first, so the cycle is met while the body of pk1,
-- which pk3 waits for, is set aside.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r3_c1 : integer = 19
-- CHECK-NEXT:     constant r0_c1 : integer = 6
-- CHECK-NEXT: t.vhd:476..487: error[DT0413]: f0 is called before its body is elaborated: the body is in the body of package pk1, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.pk2)
-- CHECK-NEXT: t.vhd:1144..1155: warning[DT0470]: the deferred constant c1 is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8), in the call of f0 (in package @work.pk2)
-- CHECK-NEXT: t.vhd:1256..1267: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is generic (g : integer := 1); end entity;
architecture a of cell is constant c : integer := g; begin end architecture;
package pk0 is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant c1 : integer;
end package;
package pk1 is
  constant c2 : integer := 3 + work.pk0.c1;
  function f1 return integer;
  constant c1 : integer;
  function f0 return integer;
end package;
package pk2 is
  constant c1 : integer;
  constant c3 : integer := 8 + work.pk1.f0;
  function f0 return integer;
end package;
package pk3 is
  function f0 return integer;
  constant c1 : integer := 8 + work.pk2.f0 + work.pk1.f1;
end package;
package body pk0 is
  constant c1 : integer := 4 + work.pk2.f0;
end package body;
package body pk1 is
  constant c1 : integer := 0;
  function f0 return integer is
    constant l0 : integer := work.pk0.ext;
  begin
    return 2;
  end function;
  function f1 return integer is
  begin
    return 9;
  end function;
end package body;
package body pk2 is
  function f0 return integer is
    constant l0 : integer := work.pk1.c1;
  begin
    return 2;
  end function;
  constant c1 : integer := 9 + work.pk3.f0;
end package body;
package body pk3 is
  function f0 return integer is
    constant l1 : integer := work.pk2.c1;
  begin
    return 4;
  end function;
end package body;
entity reader is end entity;
architecture a of reader is
  constant r3_c1 : integer := work.pk3.c1;
  constant r0_c1 : integer := work.pk0.c1;
begin end architecture;
entity top is end entity;
architecture rtl of top is begin u : entity work.cell generic map (g => 4); v : entity work.reader; end architecture;
