-- The activity of a port can be read where its association is not known, as that
-- of a port that a binding indication associates by its parts: its driver is
-- refused (WS-2, LRM 6.5.7.1, 7.3.2.1, 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.below(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of o
-- CHECK-NEXT: without item: o
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the actual of port o of instance x: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port o of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK: instance x in block 0: unit 0 [component work.top(rtl).comp] at t.vhd:{{[0-9.]+}}
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design has something it does not know, which can read the activity of o (in work.below(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port o of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NOT: error
-- FILE: t.vhd
entity below is
  port (i : in bit; o : out bit_vector(1 downto 0));
end entity;
architecture rtl of below is
begin
  o <= i & i;
end architecture;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  component comp is
    port (i : in bit; p, q : out bit);
  end component;
  for x : comp use entity work.below(rtl) port map (i => i, o(1) => p, o(0) => q);
  signal p, q : bit;
begin
  x : comp port map (i => a, p => p, q => q);
  process (p'transaction) begin end process;
end architecture;
