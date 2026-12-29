-- An external name can denote a signal anywhere in the design (LRM 8.7), so
-- where a source has one, what the design does not know can read the activity of
-- every signal (WS-2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.below(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.below(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an aggregate of several dimensions, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an aggregate of several dimensions, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
entity below is
  port (a : in bit);
end entity;
architecture rtl of below is
  signal s : bit;
begin
  s <= a;
end architecture;
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  type matrix is array (0 to 1, 0 to 1) of boolean;
begin
  x : entity work.below port map (a);
  process (a)
    variable m : matrix;
  begin
    m := ((<<signal .top.x.s : bit>>'active, true), (false, false));
  end process;
end architecture;
