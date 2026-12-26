-- Bounds of an alias that differ in every instance are reported once, for the
-- declaration, and not again for each instance (LRM 6.6.2).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:93..100: error[DT0419]: the subtype of this alias has the range 0 to 2147483647, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
end;
architecture a of leaf is
  signal v : integer range 0 to 5;
  alias n : natural is v;
begin
end;
entity top is
end;
architecture a of top is
begin
  u1 : entity work.leaf;
  u2 : entity work.leaf;
end;
