-- By default a deviation of the strict mode table is accepted, as in
-- elaboration, and the design is the same as under --strict (DS-1, LRM
-- 9.4.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK:   generic n : type 0 = 4 at
-- CHECK:   not yet emitted: attributes (DS-5)
-- CHECK-NOT: DT0912
-- FILE: t.vhd
entity leaf is generic (g : integer := 3); end entity;
architecture a of leaf is begin end architecture;
entity top is generic (n : natural := 4); end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  gi : if << constant .top.u.g : integer >> = 3 generate
  begin
  end generate;
end architecture;
