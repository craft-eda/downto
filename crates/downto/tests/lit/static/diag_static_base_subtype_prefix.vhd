-- 'BASE names no subtype outside the prefix of another attribute (DT0330),
-- and the attributes of a subtype declared by it, or by a plain subtype of
-- one, stay globally static rather than of unknown class (LRM 9.4.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ba entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.ba(a) architecture t.vhd
-- CHECK-NEXT:   subtype ip : subtype global
-- CHECK-NEXT:   103..109 0 to w : global
-- CHECK-NEXT:   103..104 0 : local
-- CHECK-NEXT:   108..109 w : global
-- CHECK-NEXT:   subtype ib : subtype unknown
-- CHECK-NEXT:   subtype pb : subtype unknown
-- CHECK-NEXT:   constant c_high : global subtype local
-- CHECK-NEXT:   187..194 ib'high : global
-- CHECK-NEXT:   constant c_plain : global subtype local
-- CHECK-NEXT:   228..235 pb'high : global
-- CHECK-NEXT: t.vhd:127..134: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity ba is
  generic (w : positive := 4);
end;
architecture a of ba is
  subtype ip is integer range 0 to w;
  subtype ib is ip'base;
  subtype pb is ib;
  constant c_high : integer := ib'high;
  constant c_plain : integer := pb'high;
begin
end;
