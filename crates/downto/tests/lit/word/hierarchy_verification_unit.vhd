-- The design has no PSL verification units. One is elaborated after the design
-- entity it is bound to and can name the signals of it, so where a source has one,
-- every driver is refused (WS-2, LRM 12.2, 14.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: a PSL verification unit can read the activity of s (LRM 14.2)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: a PSL verification unit can read the activity of s (LRM 14.2) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  generic (n : integer := 2);
  port (a, b : in bit);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  s <= a when n = 2 else b;
end architecture;
vunit v (top(rtl)) {
  signal t : bit;
  t <= s'transaction;
}
