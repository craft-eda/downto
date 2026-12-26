-- An alias whose bounds equal those the generics give its object is accepted (LRM
-- 6.6.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NOT: error
-- CHECK-NOT: warning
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
end;
