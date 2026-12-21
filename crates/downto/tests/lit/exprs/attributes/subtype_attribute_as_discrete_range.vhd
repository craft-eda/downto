-- 'SUBTYPE of a discrete object denotes a subtype, so it is a type mark
-- (LRM 6.3) and a discrete subtype indication (LRM 5.3.2.1). NVC 1.23.1
-- and GHDL 6.1.0 both reject it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 143..152 s'subtype : std.standard.integer attribute subtype
-- CHECK-NEXT: 164..165 n : std.standard.integer
-- CHECK-NEXT: 169..170 j : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure q (s : integer);
end;
package body p is
  procedure q (s : integer) is
    variable n : integer;
  begin
    for j in s'subtype loop
      n := j;
    end loop;
  end;
end;
