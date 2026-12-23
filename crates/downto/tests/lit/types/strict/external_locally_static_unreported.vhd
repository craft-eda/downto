-- An external constant name where a locally static expression is required,
-- as a case statement choice, stays unknown and is not reported under
-- --strict either: DT0912 covers static and globally static places only.
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.leaf entity t.vhd
-- CHECK-NEXT:   generic work.leaf.g : std.standard.integer
-- CHECK-NEXT: work.leaf(a) architecture t.vhd
-- CHECK-NEXT:   constant work.leaf(a).c : std.standard.integer
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   signal work.top(rtl).x : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (g : integer := 1);
end entity;
architecture a of leaf is
  constant c : integer := g;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal x : integer := 0;
begin
  u : entity work.leaf generic map (g => 3);
  process (x)
  begin
    case x is
      when << constant .top.u.c : integer >> => null;
      when others => null;
    end case;
  end process;
end architecture;
