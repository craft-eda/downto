-- The driver of a port associated by its parts has its item where no signal of
-- its net is read by its activity, and is refused where one is (WS-2, LRM
-- 6.5.7.1, 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.quiet(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign o : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.watched(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of o
-- CHECK-NEXT: without item: o
-- CHECK: unit 2: work.top(rtl)
-- CHECK: instance x in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: instance y in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design reads the activity of o (in work.watched(rtl))
-- CHECK-NOT: error
-- FILE: t.vhd
entity quiet is
  port (i : in bit; o : out bit_vector(1 downto 0));
end entity;
architecture rtl of quiet is
begin
  o <= i & i;
end architecture;
entity watched is
  port (i : in bit; o : out bit_vector(1 downto 0));
end entity;
architecture rtl of watched is
begin
  o <= i & i;
end architecture;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal p, q, r, s : bit;
begin
  x : entity work.quiet port map (i => a, o(1) => r, o(0) => s);
  y : entity work.watched port map (i => a, o(1) => p, o(0) => q);
  process (q'transaction) begin end process;
end architecture;
