-- Bounds that depend on a generic are compared in each instance (LRM 6.6.2): the
-- one with 7 is legal, the one with 5 is not.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:122..142: error[DT0419]: the subtype of this alias has the range 0 to 7, but its object has the range 0 to 5: the bounds and direction must be the same (LRM 6.6.2) (in instance :top:differs)
-- CHECK-NEXT: t.vhd:238..262: error[DT0419]: the subtype of this alias has the range 7 downto 0, but its object has the range 5 downto 0: the bounds and direction must be the same (LRM 6.6.2) (in instance :top:differs:g)
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (n : natural);
end;
architecture x of leaf is
  signal w : integer range 0 to n;
  alias seven : integer range 0 to 7 is w;
begin
  g : if n > 0 generate
    signal v : integer range n downto 0;
    alias inner : integer range 7 downto 0 is v;
  begin
  end generate;
end;
entity top is
end;
architecture x of top is
begin
  fits : entity work.leaf generic map (7);
  differs : entity work.leaf generic map (5);
end;
