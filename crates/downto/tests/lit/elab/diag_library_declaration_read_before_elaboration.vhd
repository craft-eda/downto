-- pk1.c1 calls pk0.f1, whose body reads pk3.c1. pk3 reads pk1, so pk1 comes
-- first in every order (LRM 14.2), and the call reads pk3.c1 before it is
-- elaborated (LRM 14.4.1, 14.4.2.1). That read is reported, and what does not
-- depend on it has its value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant r3_c1 : integer = 8
-- CHECK-NEXT:   constant r1_c1 : ?
-- CHECK-NEXT:   constant r1_c2 : integer = 3
-- CHECK-NEXT: t.vhd:104..115: warning[DT0468]: c1 is read before its declaration, in package pk3, is elaborated: the elaboration of that package waits, before it reaches the declaration, for the part that reads it, so the parts wait for each other and the read has no value (LRM 14.2, 14.4.1, 14.4.2.1), in the call of f1 (in package @work.pk1)
-- CHECK-NEXT: t.vhd:307..318: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk0 is
  function f1 return integer;
end package;
package pk1 is
  constant c1 : integer := 4 + work.pk0.f1;
  constant c2 : integer := 3;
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
entity top is end entity;
architecture a of top is
  constant r3_c1 : integer := work.pk3.c1;
  constant r1_c1 : integer := work.pk1.c1;
  constant r1_c2 : integer := work.pk1.c2;
begin
end architecture;
