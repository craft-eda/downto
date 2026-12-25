-- Under --strict the deviations of the strict mode table are errors of the
-- design as they are of elaboration, and the design is the same as by
-- default (DS-1, LRM 9.4.3).
-- RUN: not downto design --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK:   generic n : type 0 = 4 at
-- CHECK:   not yet emitted: attributes (DS-5)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0912]:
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
