-- Literals convert implicitly only when no interpretation needs no
-- conversion; the result of a universal operator does not convert (LRM
-- 9.3.6). With an explicit "+" of INTEGER imported, 1 + 2 in an INTEGER
-- context calls it; both reference tools do.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NEXT: 1 + 2 : std.standard.integer via work.pk."+"
-- CHECK-NEXT: 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 2 : std.standard.integer (from universal_integer)
-- FILE: t.vhd
package pk is
  function "+" (l, r : integer) return integer;
end package;
use work.pk.all;
entity e is end;
architecture a of e is
  constant c : integer := 1 + 2;
begin
end;
