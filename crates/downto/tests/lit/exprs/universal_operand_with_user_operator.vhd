-- In (1 + 2) * 3 with an INTEGER "+" imported, the inner sum must be
-- INTEGER for the INTEGER "*", so it calls the imported "+" (LRM 9.3.6).
-- Both reference tools do.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 131..142 (1 + 2) * 3 : std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 131..138 (1 + 2) : std.standard.integer
-- CHECK-NEXT: 132..137 1 + 2 : std.standard.integer via work.pk."+"
-- CHECK-NEXT: 132..133 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 136..137 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 141..142 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  function "+" (l, r : integer) return integer;
end package;
use work.pk.all;
package p is
  constant c : integer := (1 + 2) * 3;
end;
