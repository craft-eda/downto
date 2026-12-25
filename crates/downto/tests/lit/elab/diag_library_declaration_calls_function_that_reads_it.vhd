-- The initial value of pk1.c1 calls a function whose body reads pk1.c1, which
-- is not elaborated then (LRM 14.4.2.1): the read is reported.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant r1_c1 : ?
-- CHECK-NEXT: t.vhd:104..115: warning[DT0917]: c1 is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1), in the call of f1
-- CHECK-NEXT: t.vhd:205..216: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk0 is
  function f1 return integer;
end package;
package pk1 is
  constant c1 : integer := 4 + work.pk0.f1;
end package;
package body pk0 is
  function f1 return integer is
  begin
    return 1 + work.pk1.c1;
  end function;
end package body;
entity top is end entity;
architecture a of top is
  constant r1_c1 : integer := work.pk1.c1;
begin
end architecture;
